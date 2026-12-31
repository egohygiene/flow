// Restore local bundles into empty object databases. Only --restore-sources
// opts in to retaining pinned checkouts. Never fetch or initialize submodules.
import {spawnSync} from 'node:child_process'
import {bundleIdentity, bundleStat} from './bundle.mjs'
import {lstatSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync} from 'node:fs'
import {devNull, tmpdir} from 'node:os'
import {join, resolve, sep} from 'node:path'
import {parseArgs, TextDecoder} from 'node:util'
import {evaluate, refs, refDigest, reviewHistory, sameRefs} from './recovery.mjs'
import {freshDestination} from './storage.mjs'

const {values,tokens} = parseArgs({tokens:true, allowPositionals:false, strict:true, options:{
  'with-identity':{type:'boolean'}, 'restore-sources':{type:'string'},
  'mirror-parent':{type:'string'}, 'bundle-parent':{type:'string'},
}})
if (tokens.length !== Object.keys(values).length ||
    !values['mirror-parent'] || !values['bundle-parent']) {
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

const destination = values['restore-sources'] === undefined ? null : freshDestination(values['restore-sources'],[mirrors,bundles])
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

async function restore(name, repo, output = destination) {
  if (repo?.repository !== 'egohygiene/' + name || repo.branch !== 'main') throw new Error('unexpected owner')
  assertPin(repo.source_commit)
  assertPin(repo.source_tree)
  const mirror = join(mirrors, name + '.git')
  const file = join(bundles, name + '.bundle')
  const initial = bundleStat(file)
  if (!lstatSync(mirror).isDirectory() || realpathSync(mirror) !== mirror ||
      temp === mirror || temp.startsWith(mirror + sep) ||
      git(mirror, ['rev-parse','--is-bare-repository']).trim() !== 'true' ||
      realpathSync(git(mirror, ['rev-parse','--absolute-git-dir']).trimEnd()) !== mirror) {
    throw new Error('expected independent local bare mirror and ordinary bundle')
  }
  const live = list(mirror)
  const scratch = output ? join(output,name) : mkdtempSync(join(temp,'flow-restore-'))
  if (output) mkdirSync(scratch,{mode:0o700})
  try {
    git(scratch, ['init','--quiet',...(output ? [] : ['--bare']),'--template=','--object-format=sha1','--initial-branch=main','.'])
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
    const actual = list(scratch)
    sameRefs(live,actual)
    const summary = name === 'identity'
      ? {name, main:actual.get('refs/heads/main'), pinned:repo.source_commit, refs_sha256:refDigest(actual)}
      : evaluate(repo,live,advertised,actual)
    assertPin(summary.main)
    if (name !== 'identity') {
      const history = reviewHistory(repo.recovery,git(scratch,['rev-list','--branches','--tags']))
      if (history.missing.length) {
        if (summary.snapshot_matches) throw new Error('missing history despite matching refs')
        console.error(name + ' has missing historical tips. Keep earlier backups and review the restore report.')
      }
      summary.retained_history = history
    }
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
    if (output) {
      // Detach at the reviewed commit even if main has since moved forward.
      // Keep all restored branch and tag refs available for the final comparison.
      git(scratch,['update-ref','--no-deref','HEAD',repo.source_commit])
      git(scratch,['read-tree',repo.source_commit])
      git(scratch,['checkout-index','--all'])
      if (git(scratch,['rev-parse','HEAD']).trim() !== repo.source_commit ||
          git(scratch,['remote']) !== '' ||
          git(scratch,['status','--porcelain=v1','-z','--untracked-files=all','--ignore-submodules=none']) !== '') {
        throw new Error('restored checkout must match its pin with no remote')
      }
      sameRefs(live,list(scratch))
    }
    const identity = await bundleIdentity(file,initial)
    sameRefs(live, list(mirror))
    return {...summary, pinned_tree:tree, ...identity, local_restore_verified:true,
      pinned_checkout:output ? repo.source_commit : undefined}
  } finally {
    if (!output) rmSync(scratch, {recursive:true, force:true})
  }
}

async function identityBackup() {
  const opti = inventory.repositories.find(r => r.name === 'optiflow')
  const link = opti.gitlinks[0]
  if (opti.gitlinks.length !== 1 || link.path !== 'identity' ||
      link.url !== 'https://github.com/egohygiene/identity.git') throw new Error('unexpected asset source')
  assertPin(link.source_commit)
  const root = join(mirrors,'optiflow.git')
  const get = key => git(root,['config','--no-includes','--blob',opti.source_commit + ':.gitmodules',
    '--get-all','submodule.identity.' + key])
  if (git(root,['ls-tree',opti.source_commit,'--','identity']) !==
      '160000 commit ' + link.source_commit + '\tidentity\n' ||
      get('path') !== 'identity\n' || get('url') !== link.url + '\n') {
    throw new Error('Identity declaration differs from the pinned gitlink')
  }
  // Verify the asset separately. Never check it out or add a suite parent.
  return restore('identity',{repository:'egohygiene/identity',branch:'main',
    source_commit:link.source_commit, source_tree:link.source_tree, tags:[]},null)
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
  const identity = values['with-identity'] ? await identityBackup() : undefined
  const drift = reports.some(r => r.ref_review_required)
  console.log(JSON.stringify({schema_version:'flow.local-restore/v1', reports,
    retained_pinned_sources:destination ? true : undefined,
    snapshot_matches:!drift, remote_completeness_verified:false,
    identity_backup:identity, gitlink_contents_verified:identity?.local_restore_verified === true,
    submodules_initialized:false,
    hosting_metadata_verified:false, cleanup_authorized:false, cutover_authorized:false}, null, 2))
  if (drift) process.exitCode = 3
}
