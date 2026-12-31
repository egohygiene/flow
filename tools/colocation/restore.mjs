// Restore reviewed local bundles into new, empty object databases. Never
// initialize submodules, contact remotes, update a mirror or check out files.
import {spawnSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {createReadStream, lstatSync, mkdtempSync, readFileSync, realpathSync, rmSync} from 'node:fs'
import {devNull, tmpdir} from 'node:os'
import {join, resolve, sep} from 'node:path'
import {parseArgs, TextDecoder} from 'node:util'
import {evaluate, refs, sameRefs} from './recovery.mjs'

const {values} = parseArgs({allowPositionals:false, strict:true, options:{
  'mirror-parent':{type:'string'}, 'bundle-parent':{type:'string'},
}})
if (!values['mirror-parent'] || !values['bundle-parent']) {
  throw new Error('supply --mirror-parent and --bundle-parent')
}
const mirrors = realpathSync(resolve(values['mirror-parent']))
const bundles = realpathSync(resolve(values['bundle-parent']))
const temp = realpathSync(tmpdir())
const inventory = JSON.parse(readFileSync(new URL('../../docs/work/88/colocation/sources.json', import.meta.url)))
const cohort = ['flow','renderflow','optiflow','aniflow']
if (inventory.schema_version !== 'flow.source-preservation/v1' ||
    inventory.transfer_authorized !== false || inventory.repositories.length !== cohort.length) {
  throw new Error('unexpected preservation contract')
}

const decoder = new TextDecoder('utf-8', {fatal:true, ignoreBOM:true})
const env = Object.fromEntries(Object.entries(process.env)
  .filter(([key]) => ['PATH','SystemRoot','TMP','TEMP','HOME','USERPROFILE'].includes(key)))
Object.assign(env, {GIT_CONFIG_NOSYSTEM:'1', GIT_CONFIG_GLOBAL:devNull, GIT_ALLOW_PROTOCOL:'',
  GIT_OPTIONAL_LOCKS:'0', GIT_NO_LAZY_FETCH:'1', GIT_NO_REPLACE_OBJECTS:'1',
  GIT_TERMINAL_PROMPT:'0', LC_ALL:'C'})

function git(cwd, args, input) {
  const p = spawnSync('git', ['-c','core.fsmonitor=false','-c','gc.auto=0',...args],
    {cwd, input, shell:false, env, timeout:600000, maxBuffer:16 * 1024 * 1024})
  if (p.error || p.signal || p.status !== 0) throw new Error('restore failed at git ' + args[0])
  return decoder.decode(p.stdout)
}

function list(cwd) {
  return refs(git(cwd, ['show-ref','--heads','--tags']))
}

function assertPin(value) {
  if (typeof value !== 'string' || !/^[a-f0-9]{40}$/.test(value)) throw new Error('invalid pin')
}

async function restore(name, repo) {
  if (repo?.repository !== 'egohygiene/' + name || repo.branch !== 'main') throw new Error('unexpected owner')
  assertPin(repo.source_commit)
  assertPin(repo.source_tree)
  const mirror = join(mirrors, name + '.git')
  const file = join(bundles, name + '.bundle')
  const initial = lstatSync(file, {bigint:true})
  if (!initial.isFile() || initial.size === 0n || realpathSync(file) !== file ||
      !lstatSync(mirror).isDirectory() || realpathSync(mirror) !== mirror ||
      temp === mirror || temp.startsWith(mirror + sep) ||
      git(mirror, ['rev-parse','--is-bare-repository']).trim() !== 'true' ||
      realpathSync(git(mirror, ['rev-parse','--absolute-git-dir']).trimEnd()) !== mirror) {
    throw new Error('expected independent local bare mirror and ordinary bundle')
  }
  const live = list(mirror)
  const scratch = mkdtempSync(join(temp, 'flow-restore-'))
  try {
    git(scratch, ['init','--quiet','--bare','--template=','--object-format=sha1','--initial-branch=main','.'])
    // Empty scratch has no alternates or local prerequisites. Incremental
    // bundles must fail here even when their base is present in the mirror.
    git(scratch, ['bundle','verify',file])
    const advertised = refs(git(scratch, ['bundle','list-heads',file]))
    sameRefs(live, advertised)
    const unpacked = refs(git(scratch, ['bundle','unbundle',file]))
    sameRefs(advertised, unpacked)
    const batch = [...unpacked].map(([ref, oid]) => 'create ' + ref + '\0' + oid + '\0').join('')
    git(scratch, ['update-ref','--stdin','-z'], batch)
    git(scratch, ['fsck','--full','--no-dangling','--no-reflogs'])
    const summary = evaluate(repo, live, advertised, list(scratch))
    const tree = git(scratch, ['rev-parse','--verify',repo.source_commit + '^{tree}']).trim()
    if (tree !== repo.source_tree) throw new Error('pinned source tree differs')
    git(scratch, ['merge-base','--is-ancestor',repo.source_commit,summary.main])
    for (const tag of repo.tags) {
      assertPin(tag.ref_sha)
      assertPin(tag.commit)
      if (git(scratch, ['rev-parse','--verify',tag.ref_sha + '^{commit}']).trim() !== tag.commit) {
        throw new Error('peeled tag target differs')
      }
    }
    const hash = createHash('sha256')
    for await (const chunk of createReadStream(file)) hash.update(chunk)
    const final = lstatSync(file, {bigint:true})
    if (!['dev','ino','size','mtimeNs','ctimeNs'].every(key => final[key] === initial[key])) {
      throw new Error('bundle changed while reading')
    }
    sameRefs(live, list(mirror))
    return {...summary, pinned_tree:tree, bundle_sha256:hash.digest('hex'),
      bundle_bytes:initial.size.toString(), local_restore_verified:true}
  } finally {
    rmSync(scratch, {recursive:true, force:true})
  }
}

const reports = []
for (const name of cohort) {
  try {
    reports.push(await restore(name, inventory.repositories.find(r => r.name === name)))
  } catch (error) {
    console.error(name + ': ' + error.message)
    process.exitCode = 1
    break
  }
}
if (reports.length === cohort.length) {
  const drift = reports.some(r => r.ref_review_required)
  console.log(JSON.stringify({schema_version:'flow.local-restore/v1', reports,
    snapshot_matches:!drift, remote_completeness_verified:false, gitlink_contents_verified:false,
    hosting_metadata_verified:false, cleanup_authorized:false, cutover_authorized:false}, null, 2))
  if (drift) process.exitCode = 3
}
