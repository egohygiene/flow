import assert from 'node:assert/strict'
import {checkStudio} from './studio.mjs'

const pins = {head:'1'.repeat(40),routes:'a'.repeat(64),binary:'b'.repeat(64),
  fixture:'c'.repeat(64),expectations:{kind:'synthetic_fixture_only'}}
const observations = []
const report = {schema_version:'flow.studio-refresh-rehearsal/v1',kind:'local_cli_synthetic_bytes',
  source:pins.head,renderflow_source:pins.head,clean:true,renderflow_clean:true,originals_preserved:true,
  release_qualified:false,provider_invoked:false,binary_sha256:pins.binary,fixture_sha256:pins.fixture,
  renderflow_report_sha256:pins.routes,fixture:pins.expectations,observations}
const observed = (name,extra = {}) => observations.push({name,packet:'d'.repeat(64),
  preview:'e'.repeat(64),verified:[],...extra})
for (const name of ['default','quality','storage','compatibility','full','configured pair',
  'target override','Renderflow evidence','no publishing','saved target needs current selection']) observed(name)
for (const name of ['false sharing','false loss','cycle','no target injection']) {
  observations.push({name,refused:'invalid_input'})
}
for (const name of ['stale packet','stale receipt','stale preview pin','inner preview tampering']) {
  observations.push({name,refused:'stale_plan'})
}
for (const name of ['retain incompatible subset','approval mixing']) observations.push({name,refused:'usage'})
observed('new lock',{changed:['compact'],new_outputs:['compact']})
observed('version',{changed:['compact']})
observed('configuration',{changed:['review','compact']})
observed('membership only',{changed:[]})
for (const name of ['source','effective profile']) observed(name,{changed:['archive','listening','stream']})
observed('peak refusal',{resources:'refused'})
observed('missing estimate',{resources:'unknown'})
for (const name of ['interrupted','recheck']) observed(name,{verified:['archive','listening','lyrics']})
for (const name of ['owner supplied completion','replay']) {
  observed(name,{verified:['archive','listening','lyrics','review']})
}
for (const name of ['missing','damage']) observed(name,{verified:['lyrics','review']})
assert.equal(checkStudio(report,pins),report)
const find = (x,name) => x.observations.find(row => row.name === name)
for (const mutate of [
  x => x.source = '0'.repeat(40),
  x => x.renderflow_clean = false,
  x => x.provider_invoked = true,
  x => x.originals_preserved = false,
  x => x.binary_sha256 = pins.fixture,
  x => x.renderflow_report_sha256 = pins.fixture,
  x => x.observations.push(x.observations[0]),
  x => find(x,'storage').preview = '',
  x => find(x,'cycle').refused = 'usage',
  x => find(x,'effective profile').changed.push('review'),
  x => find(x,'new lock').new_outputs = [],
  x => find(x,'missing estimate').resources = 'ready',
  x => find(x,'recheck').preview = 'f'.repeat(64),
  x => find(x,'replay').verified.pop(),
  x => find(x,'damage').verified.push('listening'),
]) {
  const changed = structuredClone(report)
  mutate(changed)
  assert.throws(() => checkStudio(changed,pins),/Studio|invalidation|recovery/)
}
