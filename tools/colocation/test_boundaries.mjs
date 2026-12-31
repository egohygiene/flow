import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {checkBoundaries, checkCompiler} from './boundaries.mjs'

const inventory = JSON.parse(readFileSync(new URL('../../docs/work/88/colocation/sources.json', import.meta.url)))
const packages = inventory.repositories.flatMap(r => r.cargo.manifests.filter(x => x.package).map(x => ({
  owner:r.name, name:x.package, version:x.version, manifest:x.path, dependencies:[],
})))
const get = name => packages.find(p => p.name === name)
for (const pkg of ['renderflow-api','renderflow-cli','renderflow-plugin-sdk']) {
  get(pkg).dependencies.push({name:'renderflow', path:'crates/renderflow-core/Cargo.toml'})
}
get('optiflow-fuzz').dependencies.push({name:'optiflow', path:'Cargo.toml'})
const result = checkBoundaries(inventory, packages)
assert.equal(result.packages.length, 8)
assert.equal(result.owner_paths.length, 4)
assert.throws(() => checkBoundaries(inventory, packages.slice(1)), /incomplete/)
assert.throws(() => checkBoundaries(inventory, packages.concat(packages[0])), /duplicate/)
for (const dep of [
  {name:'renderflow', rename:'codec', path:'../renderflow/crates/renderflow-core/Cargo.toml'},
  {name:'optiflow', rename:'scanner', source:'registry+example', kind:'dev'},
  {name:'unrelated', path:'vendor/Cargo.toml'},
  {name:'unrelated', source:null},
  {name:'unrelated', source:'unreviewed+local'},
  {name:'unrelated', source:'git+https://example.invalid/library?branch=main'},
]) {
  get('aniflow').dependencies.push(dep)
  assert.throws(() => checkBoundaries(inventory, packages), /dependency|path/)
  get('aniflow').dependencies.pop()
}
get('flow').dependencies.push({name:'serde',source:'registry+https://example.invalid/index'})
assert.equal(checkBoundaries(inventory, packages).packages.length, 8)
const render = inventory.repositories.find(r => r.name === 'renderflow')
assert.equal(checkCompiler(render, 'rustc 1.94.0 (example)\n'), 'rustc 1.94.0 (example)')
assert.equal(checkCompiler(render, 'rustc 1.100.1'), 'rustc 1.100.1')
for (const version of ['rustc 1.85.0','rustc 1.94.0-nightly','cargo 1.94.0','rustc 2.0.0']) {
  assert.throws(() => checkCompiler(render, version), /stable Rust/)
}
get('renderflow-cli').dependencies[0].path = 'crates/other/Cargo.toml'
assert.throws(() => checkBoundaries(inventory, packages), /unreviewed path/)
get('renderflow-cli').dependencies = []
assert.throws(() => checkBoundaries(inventory, packages), /missing own-library/)
