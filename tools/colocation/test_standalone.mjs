import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {buildArgs, checkHelp, components, inspectLayout} from './standalone.mjs'

const inventory = JSON.parse(readFileSync(new URL('../../docs/work/88/colocation/sources.json', import.meta.url)))
const repos = components.map(c => inventory.repositories.find(r => r.name === c.name))
const source = {schema_version:'flow.layout-rehearsal/v2',local_rehearsal_only:true,
  transfer_authorized:false, commits_created:0, parity:{temporary_tree:'a'.repeat(40)},
  candidate:{head:'b'.repeat(40), tree:'a'.repeat(40), parents:repos.map(r => r.source_commit),
    adoption_authorized:false, parity:{verified_entries:repos.reduce((n,r) => n+r.counts.entries,0)}},
  cargo:{packages:repos.flatMap(r => r.cargo.manifests.map(m => m.package)).filter(Boolean).sort(),
    owner_paths:['one','two','three','four'],
    versions:Object.fromEntries(repos.map(r => [r.name,'cargo 1.95.0'])),
    compilers:Object.fromEntries(repos.flatMap(r => r.cargo.locks.map(l => [r.name + '/' + l,'rustc 1.95.0'])))}}
inspectLayout(source,inventory,structuredClone(source))
for (const mutate of [
  x => x.commits_created++,
  x => x.transfer_authorized = true,
  x => x.candidate.parents.reverse(),
  x => x.candidate.parity.verified_entries--,
  x => x.cargo.packages.pop(),
  x => delete x.cargo.compilers['optiflow/fuzz/Cargo.lock'],
  x => x.candidate.head = 'd'.repeat(40),
  x => x.cargo.versions.renderflow = 'changed',
]) {
  const after = structuredClone(source)
  mutate(after)
  assert.throws(() => inspectLayout(after,inventory,source), /verified|mismatch|incomplete|changed/)
}
const target = '/tmp/build µ'
for (const component of components) {
  const name = component.name
  const pkg = name === 'renderflow' ? 'renderflow-cli' : name
  assert.deepEqual(buildArgs(component,target),['build','--frozen','--package',pkg,'--bin',name,'--target-dir',target])
  checkHelp(name,name === 'flow' ? 'flow COMMAND\nCommands: help, version' : 'Usage: ' + name + ' [OPTIONS]')
  assert.throws(() => checkHelp(name,''), /unexpected help/)
  assert.throws(() => checkHelp(name,'Usage: other-tool [COMMAND]'), /unexpected help/)
}
assert.throws(() => checkHelp('flow','Usage: renderflow --help'), /unexpected help/)
