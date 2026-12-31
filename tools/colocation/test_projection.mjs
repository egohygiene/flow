import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {parseListing, project, verifyProjection, verifyTrees, identityOverlay} from './projection.mjs'

const inventory = JSON.parse(readFileSync(new URL('../../docs/work/88/colocation/sources.json', import.meta.url)))
const sha = 'a'.repeat(40)
const sources = {}
for (const repo of inventory.repositories) {
  const files = '100755 blob ' + sha + '      11\tcafé name\0' +
    repo.gitlinks.map(g => '160000 commit ' + g.source_commit + '       -\t' + g.path + '\0').join('')
  const entries = parseListing(files)
  sources[repo.name] = {commit:repo.source_commit, tree:repo.source_tree, entries}
  repo.counts = {entries:entries.length, executable:1, links:0, bytes:11, gitlinks:repo.gitlinks.length}
}
const expected = project(inventory, sources)
assert.equal(expected.length, 5)
const check = entries => verifyProjection(expected, entries)
const observed = check([...expected].reverse())
assert.deepEqual(observed.gitlinks, ['projects/optiflow/identity'])
assert.equal(observed.adoption_authorized, false)
assert.throws(() => parseListing('truncated'), /truncated/)
assert.throws(() => check(expected.slice(1)), /missing path/)
assert.throws(() => check([...expected,expected[0]]), /duplicate/)
for (const change of [{mode:'100644'}, {size:10}, {sha:'b'.repeat(40)}, {path:'rewritten'}]) {
  assert.throws(() => check([{...expected[0], ...change},...expected.slice(1)]), /changed/)
}
const refuse = (mutate, reason) => {
  const test = structuredClone(sources)
  mutate(test)
  assert.throws(() => project(inventory, test), reason)
}
refuse(s => { s.aniflow.commit = sha }, /revision/)
refuse(s => { s.flow.entries[0].path = 'projects/extra' }, /occupied/)
refuse(s => { s.optiflow.entries[1].sha = sha }, /submodule/)
refuse(s => { s.renderflow.entries[0].mode = '120000' }, /mode/)
refuse(s => { s.aniflow.entries[0].path = '../input' }, /unsafe/)
refuse(s => { s.flow.entries.push({...s.flow.entries[0], path:'CAFE\u0301 NAME'}) }, /collision/)
refuse(s => { s.optiflow.entries.push({...s.optiflow.entries[0], path:'identity/nested'}) }, /collision/)

const {projects_tree:projects, root_tree:root} = inventory.projection
verifyTrees(inventory.projection,projects,root)
for (const [lock,child,tree] of [
  [null,projects,root], [inventory.projection,root,projects],
  [inventory.projection,sha,root], [inventory.projection,projects,sha],
  [{projects_tree:'bad',root_tree:root},'bad',root],
]) assert.throws(() => verifyTrees(lock,child,tree), /assembled Git trees/)

const url = 'https://github.com/egohygiene/identity.git'
const declaration = '[submodule "identity"]\n\tpath = identity\n\turl = ' + url + '\n'
const registration = '[submodule "optiflow-identity"]\n\tpath = projects/optiflow/identity\n\turl = ' + url + '\n\tupdate = none\n'
const lock = {schema:'identity.consumer-lock/v1',consumer:'egohygiene/optiflow',
  repository:'egohygiene/identity',path:'identity',url,revision_kind:'git-commit',
  revision:inventory.repositories.find(r => r.name === 'optiflow').gitlinks[0].source_commit}
const {registration_blob:blob,root_tree:overlay} = inventory.identity_proposal
const review = (entry = lock, previous = declaration, file = registration, id = blob, tree = overlay) =>
  identityOverlay(inventory,entry,previous,file,id,tree)
assert.equal(review().path,'.gitmodules')
assert.equal(review().size,registration.length)
assert.throws(() => review({...lock,revision:sha}),/consumer lock/)
assert.throws(() => review({...lock,url:'https://example.invalid/'}),/consumer lock/)
assert.throws(() => review({...lock,path:'projects/optiflow/identity'}),/consumer lock/)
assert.throws(() => review(lock,registration),/registration/)
assert.throws(() => review(lock,declaration,registration.replace('none','checkout')),/registration/)
assert.throws(() => review(lock,declaration,registration + '\tbranch = main\n'),/registration/)
assert.throws(() => review(lock,declaration,registration,sha),/overlay/)
assert.throws(() => review(lock,declaration,registration,blob,root),/overlay/)
