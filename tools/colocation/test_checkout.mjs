// Opt-in native smoke test. Use disposable toy sources and no network.
import assert from 'node:assert/strict'
import {execFileSync, spawnSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs'
import {devNull, tmpdir} from 'node:os'
import {delimiter, join} from 'node:path'
import {refs, refDigest} from './recovery.mjs'

const base = mkdtempSync(join(tmpdir(),'flow checkout '))
const env = Object.fromEntries(Object.entries(process.env)
  .filter(([key]) => ['PATH','SystemRoot','TEMP','TMP','TMPDIR','HOME','USERPROFILE'].includes(key)))
Object.assign(env, {GIT_CONFIG_NOSYSTEM:'1',GIT_CONFIG_GLOBAL:devNull,GIT_ALLOW_PROTOCOL:'',
  GIT_AUTHOR_NAME:'Test',GIT_COMMITTER_NAME:'Test',GIT_AUTHOR_EMAIL:'test@example.invalid',
  GIT_COMMITTER_EMAIL:'test@example.invalid',GIT_TERMINAL_PROMPT:'0'})
const exec = {env,encoding:'utf8',timeout:30000,shell:false}
const git = (cwd,...args) => execFileSync('git',args,{...exec,cwd}).trimEnd()
const sources = join(base,'sources')
const mirrors = join(base,'mirrors')
const bundles = join(base,'bundles')
const recovered = join(base,'restored inputs')
const tools = join(base,'tools','colocation')
const docs = join(base,'docs','work','88','colocation')
const candidate = join(base,'new checkout µ')
const link = 'a'.repeat(40)
const file = 'sample µ.md'

function source(name) {
  const root = join(sources,name)
  mkdirSync(root)
  git(root,'init','--template=','--object-format=sha1','--initial-branch=main','--quiet','.')
  writeFileSync(join(root,file),name)
  git(root,'add','--',file)
  const gitlinks = []
  if (name === 'optiflow') {
    git(root,'update-index','--add','--cacheinfo','160000,' + link + ',identity')
    gitlinks.push({path:'identity',source_commit:link,url:'https://github.com/egohygiene/identity.git'})
    mkdirSync(join(root,'identity'))
  }
  git(root,'commit','--quiet','-m',name)
  const mirror = join(mirrors,name + '.git')
  execFileSync('git',['clone','--quiet','--mirror','--no-hardlinks','--template=',root,mirror],
    {...exec,cwd:base,env:{...env,GIT_ALLOW_PROTOCOL:'file'}})
  const history = []
  if (name === 'flow') {
    const archived = git(mirror,'commit-tree',git(mirror,'rev-parse','HEAD^{tree}'),'-m','archived history')
    git(mirror,'update-ref','refs/heads/archive',archived)
    history.push(archived)
  }
  git(mirror,'bundle','create',join(bundles,name + '.bundle'),'--branches','--tags')
  const recovery = {branch_count:1 + history.length,tag_count:0,
    non_default_disposition:{in_main_history:0,merged_pr_with_matching_head:0,
      other_matching_tree:history.length,distinct_tree:0},
    retained_tips:{merged_pr_with_matching_head:[],other_matching_tree:history,distinct_tree:[]},
    refs_sha256:refDigest(refs(
    git(mirror,'show-ref','--heads','--tags') + '\n'))}
  return {name,repository:'egohygiene/' + name,branch:'main',tags:[],recovery,destination:name === 'flow' ? '.' : 'projects/' + name,
    source_commit:git(root,'rev-parse','HEAD'),source_tree:git(root,'rev-parse','HEAD^{tree}'),
    gitlinks,counts:{entries:1+gitlinks.length,bytes:name.length,executable:0,links:0,gitlinks:gitlinks.length}}
}

function restore(extra, status = 0) {
  const p = spawnSync(process.execPath,[join(tools,'restore.mjs'),'--mirror-parent',mirrors,
    '--bundle-parent',bundles,...extra],{...exec,cwd:base})
  if (p.error) throw p.error
  assert.equal(p.status,status,p.stderr)
  if (status === 1) {
    assert.equal(p.stdout,'')
    return
  }
  return JSON.parse(p.stdout)
}

function run(args, failure, parent = sources) {
  const p = spawnSync(process.execPath,[join(tools,'rehearse.mjs'),'--source-parent',parent,...args],
    {...exec,cwd:base})
  if (p.error) throw p.error
  if (failure) {
    assert.notEqual(p.status,0)
    assert.match(p.stderr,failure)
    assert.equal(p.stdout,'')
    return
  }
  assert.equal(p.status,0,p.stderr)
  return JSON.parse(p.stdout)
}

try {
  for (const path of [tools,docs,sources,mirrors,bundles]) mkdirSync(path,{recursive:true})
  for (const name of ['rehearse','projection','boundaries','candidate','restore','recovery','storage','chain','replay','bundle']) {
    copyFileSync(new URL('./' + name + '.mjs',import.meta.url),join(tools,name + '.mjs'))
  }
  const repositories = ['flow','renderflow','optiflow','aniflow'].map(source)
  writeFileSync(join(docs,'sources.json'),JSON.stringify({
    schema_version:'flow.source-preservation/v1', transfer_authorized:false, repositories,
    // Four UTF-8 sample filenames, ASCII owner bytes and the uninitialized link.
    projection:{projects_tree:'ae0be2a1ff23e42951873d4ca6f8c59c369a3344',root_tree:'3e81a65c4dbac7439a804673e737bcb31787ee96'},
  }))
  const ordinary = restore([])
  assert.equal(ordinary.snapshot_matches,true)
  assert.equal(ordinary.reports.length,4)
  assert.deepEqual(ordinary.reports[0].retained_history,{expected:1,reachable:1,missing:[]})
  assert.equal(ordinary.retained_pinned_sources,undefined)
  restore(['--restore-sources',join(mirrors,'new')],1)
  restore(['--restore-sources',sources],1)
  const mirror = join(mirrors,'flow.git')
  const pin = repositories[0]
  const next = git(mirror,'commit-tree',pin.source_tree,'-p',pin.source_commit,'-m','later tip')
  git(mirror,'update-ref','refs/heads/main',next,pin.source_commit)
  restore([],1) // Bundle is now stale.
  // Move only the synthetic archive ref. Its old tree still exists on
  // main, but the archived commit will be absent from the new bundle.
  const archived = pin.recovery.retained_tips.other_matching_tree[0]
  git(mirror,'update-ref','refs/heads/archive',pin.source_commit,archived)
  git(mirror,'bundle','create',join(bundles,'flow.bundle'),'--branches','--tags')
  const retained = restore(['--restore-sources',recovered],3)
  assert.equal(retained.snapshot_matches,false)
  assert.deepEqual(retained.reports[0].retained_history,{expected:1,reachable:0,missing:[archived]})
  assert.equal(retained.retained_pinned_sources,true)
  assert.equal(retained.cleanup_authorized,false)
  for (const repo of repositories) {
    const root = join(recovered,repo.name)
    assert.equal(git(root,'rev-parse','HEAD'),repo.source_commit)
    assert.equal(git(root,'remote'),'')
    assert.equal(git(root,'rev-parse','refs/heads/main'),repo.name === 'flow' ? next : repo.source_commit)
    assert.equal(retained.reports.find(r => r.name === repo.name).pinned_checkout,repo.source_commit)
  }
  restore(['--restore-sources',recovered],1)
  const create = ['--create-candidate',candidate]
  const verify = ['--candidate-root',candidate]
  assert.equal(run([]).commits_created,0)
  run([...create,'--cargo'],/verify Cargo separately/)
  run([...create,...verify],/one new/)
  run(['--create-candidate',join(sources,'flow','nested')],/outside all Git/)
  assert.equal(existsSync(candidate),false)
  const report = run(create,undefined,recovered)
  assert.equal(report.schema_version,'flow.layout-rehearsal/v2')
  assert.equal(report.commits_created,1)
  assert.equal(report.local_rehearsal_only,true)
  assert.equal(report.transfer_authorized,false)
  assert.deepEqual(report.candidate.parents,repositories.map(r => r.source_commit))
  assert.deepEqual(report.candidate.parity.gitlinks,['projects/optiflow/identity'])
  assert.equal(report.candidate.parity.verified_entries,5)
  assert.equal(git(candidate,'remote'),'')
  assert.equal(existsSync(join(candidate,'.git','objects','info','alternates')),false)
  assert.equal(existsSync(join(candidate,'projects','optiflow','identity','.git')),false)
  for (const repo of repositories) {
    assert.equal(readFileSync(join(candidate,repo.destination,file),'utf8'),repo.name)
    assert.equal(git(join(sources,repo.name),'rev-parse','HEAD'),repo.source_commit)
    assert.equal(git(join(sources,repo.name),'branch','--format=%(refname)'),'refs/heads/main')
  }
  run(create,/must not exist/)
  assert.deepEqual(run(verify).candidate,report.candidate)
  writeFileSync(join(candidate,file),'edited')
  run(verify,/clean checkout/)
  assert.equal(readFileSync(join(candidate,file),'utf8'),'edited')

  // Exercise the additional asset restore independently of the pinned
  // mechanical fixture above. The Flow mirror still contains its later tip.
  const asset = source('identity')
  const root = join(sources,'optiflow')
  const opti = repositories.find(r => r.name === 'optiflow')
  const declaration = opti.gitlinks[0]
  const config = '[submodule "identity"]\n\tpath = identity\n\turl = ' + declaration.url + '\n'
  writeFileSync(join(root,'.gitmodules'),config)
  git(root,'add','--','.gitmodules')
  git(root,'update-index','--add','--cacheinfo','160000,' + asset.source_commit + ',identity')
  git(root,'commit','--quiet','-m','asset declaration')
  const bare = join(mirrors,'optiflow.git')
  execFileSync('git',['fetch','--quiet','--no-tags',root,'refs/heads/main:refs/heads/main'],
    {...exec,cwd:bare,env:{...env,GIT_ALLOW_PROTOCOL:'file'}})
  git(bare,'bundle','create',join(bundles,'optiflow.bundle'),'--branches','--tags')
  opti.source_commit = git(root,'rev-parse','HEAD')
  opti.source_tree = git(root,'rev-parse','HEAD^{tree}')
  declaration.source_commit = asset.source_commit
  declaration.source_tree = asset.source_tree
  const inventoryFile = join(docs,'sources.json')
  const update = () => writeFileSync(inventoryFile,JSON.stringify({
    schema_version:'flow.source-preservation/v1',transfer_authorized:false,repositories,
  }))
  update()
  const withAsset = restore(['--with-identity'],3)
  assert.equal(withAsset.reports.length,4)
  assert.equal(withAsset.gitlink_contents_verified,true)
  assert.equal(withAsset.identity_backup.pinned,asset.source_commit)
  assert.equal(withAsset.submodules_initialized,false)
  // Assemble a second expectation independently via a Git index. The
  // driver under test creates its trees with mktree in another repository.
  opti.counts.entries++
  opti.counts.bytes += Buffer.byteLength(config)
  const independent = join(base,'index.git')
  mkdirSync(independent)
  git(independent,'init','--template=','--object-format=sha1','--bare','--quiet','.')
  const stores = repositories.map(r => join(sources,r.name,'.git','objects')).join(delimiter)
  const index = (...args) => execFileSync('git',args,{...exec,cwd:independent,
    env:{...env,GIT_ALTERNATE_OBJECT_DIRECTORIES:stores}}).trimEnd()
  index('read-tree',pin.source_tree)
  // --prefix enables merge mode. Keep these reads index-only because
  // the independent repository is bare. The initial plain read needs no -i.
  for (const repo of repositories.slice(1)) {
    index('read-tree','-i','--prefix=' + repo.destination + '/',repo.source_tree)
  }
  const tree = index('write-tree')
  for (const repo of repositories.slice(1)) {
    assert.equal(index('rev-parse','--verify',tree + ':' + repo.destination),repo.source_tree)
  }
  const projection = {root_tree:tree,projects_tree:index('rev-parse',tree + ':projects')}
  writeFileSync(inventoryFile,JSON.stringify({
    schema_version:'flow.source-preservation/v1',transfer_authorized:false,repositories,projection,
  }))
  const capture = {schema_version:'flow.public-git-capture/v2',cutover_authorized:false,
    observations:[...repositories,asset].map(r => {
      const dir = join(mirrors,r.name + '.git')
      const listing = refs(git(dir,'show-ref','--heads','--tags') + '\n')
      const bytes = readFileSync(join(bundles,r.name + '.bundle'))
      return {name:r.name,main:listing.get('refs/heads/main'),
        bundle_bytes:String(bytes.length),bundle_sha256:createHash('sha256').update(bytes).digest('hex'),
        heads_and_tags:listing.size,refs_sha256:refDigest(listing)}
    })}
  writeFileSync(join(base,'capture.json'),JSON.stringify(capture))
  const runs = mkdtempSync(join(tmpdir(),'flow replay '))
  try {
    const target = join(runs,'first run')
    const args = [join(tools,'replay.mjs'),'--backup-root',base,'--run-root',target]
    const result = spawnSync(process.execPath,args,{...exec,cwd:base,timeout:120000})
    assert.equal(result.status,0,result.stderr)
    const report = JSON.parse(result.stdout)
    assert.equal(report.independent_clone_verified,true)
    assert.equal(report.captured_bundle_bytes_verified,true)
    assert.equal(report.candidate.tree,tree)
    assert.deepEqual(report.snapshot_drift,['flow','optiflow'])
    assert.equal(git(join(target,'clone'),'remote'),'')
    assert.equal(existsSync(join(target,'sources','identity')),false)
    assert.equal(JSON.parse(readFileSync(join(target,'summary.json'))).cutover_authorized,false)
    assert.notEqual(spawnSync(process.execPath,args,{...exec,cwd:base}).status,0)

    // Same refs, same number of bytes, different expected Identity checksum.
    capture.observations[4].bundle_sha256 = '0'.repeat(64)
    writeFileSync(join(base,'capture.json'),JSON.stringify(capture))
    const rejected = join(runs,'mismatch')
    const invalid = spawnSync(process.execPath,[...args.slice(0,-1),rejected],
      {...exec,cwd:base,timeout:120000})
    assert.equal(invalid.status,1,invalid.stderr)
    assert.match(invalid.stderr,/bundle differs from capture for identity/)
    assert.equal(invalid.stdout,'')
    assert.equal(existsSync(join(rejected,'candidate')),false)
    assert.equal(existsSync(join(rejected,'summary.json')),false)
  } finally {
    rmSync(runs,{recursive:true,force:true})
  }
  declaration.url = 'https://example.invalid/identity.git'
  update()
  restore(['--with-identity'],1)
} finally {
  rmSync(base,{recursive:true,force:true})
}
