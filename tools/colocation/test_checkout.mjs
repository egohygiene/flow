// Opt-in native smoke test. Use disposable toy sources and no network.
import assert from 'node:assert/strict'
import {execFileSync, spawnSync} from 'node:child_process'
import {copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs'
import {devNull, tmpdir} from 'node:os'
import {join} from 'node:path'

const base = mkdtempSync(join(tmpdir(),'flow checkout '))
const env = Object.fromEntries(Object.entries(process.env)
  .filter(([key]) => ['PATH','SystemRoot','TEMP','TMP','TMPDIR','HOME','USERPROFILE'].includes(key)))
Object.assign(env, {GIT_CONFIG_NOSYSTEM:'1',GIT_CONFIG_GLOBAL:devNull,GIT_ALLOW_PROTOCOL:'',
  GIT_AUTHOR_NAME:'Test',GIT_COMMITTER_NAME:'Test',GIT_AUTHOR_EMAIL:'test@example.invalid',
  GIT_COMMITTER_EMAIL:'test@example.invalid',GIT_TERMINAL_PROMPT:'0'})
const exec = {env,encoding:'utf8',timeout:30000,shell:false}
const git = (cwd,...args) => execFileSync('git',args,{...exec,cwd}).trimEnd()
const sources = join(base,'sources')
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
  return {name,repository:'egohygiene/' + name,destination:name === 'flow' ? '.' : 'projects/' + name,
    source_commit:git(root,'rev-parse','HEAD'),source_tree:git(root,'rev-parse','HEAD^{tree}'),
    gitlinks,counts:{entries:1+gitlinks.length,bytes:name.length,executable:0,links:0,gitlinks:gitlinks.length}}
}

function run(args, failure) {
  const p = spawnSync(process.execPath,[join(tools,'rehearse.mjs'),'--source-parent',sources,...args],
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
  for (const path of [tools,docs,sources]) mkdirSync(path,{recursive:true})
  for (const name of ['rehearse','projection','boundaries','candidate']) {
    copyFileSync(new URL('./' + name + '.mjs',import.meta.url),join(tools,name + '.mjs'))
  }
  const repositories = ['flow','renderflow','optiflow','aniflow'].map(source)
  writeFileSync(join(docs,'sources.json'),JSON.stringify({
    schema_version:'flow.source-preservation/v1', transfer_authorized:false, repositories,
    // Four UTF-8 sample filenames, ASCII owner bytes and the uninitialized link.
    projection:{projects_tree:'ae0be2a1ff23e42951873d4ca6f8c59c369a3344',root_tree:'3e81a65c4dbac7439a804673e737bcb31787ee96'},
  }))
  const create = ['--create-candidate',candidate]
  const verify = ['--candidate-root',candidate]
  assert.equal(run([]).commits_created,0)
  run([...create,'--cargo'],/verify Cargo separately/)
  run([...create,...verify],/one new/)
  run(['--create-candidate',join(sources,'flow','nested')],/outside all Git/)
  assert.equal(existsSync(candidate),false)
  const report = run(create)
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
} finally {
  rmSync(base,{recursive:true,force:true})
}
