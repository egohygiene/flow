// Check the existing Studio rehearsal against this specific import, binary
// and fixture. No commands are assembled from the reported observations.
const digest = value => typeof value === 'string' && /^[a-f0-9]{64}$/.test(value)
const same = (a,b) => JSON.stringify(a) === JSON.stringify(b)

export function checkStudio(report, pins) {
  if (report?.schema_version !== 'flow.studio-refresh-rehearsal/v1' ||
      report.kind !== 'local_cli_synthetic_bytes' || report.source !== pins.head ||
      report.renderflow_source !== pins.head || report.clean !== true || report.renderflow_clean !== true ||
      report.originals_preserved !== true || report.release_qualified !== false || report.provider_invoked !== false ||
      !digest(pins.binary) || report.binary_sha256 !== pins.binary ||
      !digest(pins.fixture) || report.fixture_sha256 !== pins.fixture ||
      !digest(pins.routes) || report.renderflow_report_sha256 !== pins.routes ||
      !same(report.fixture,pins.expectations) || !Array.isArray(report.observations)) {
    throw new Error('Studio evidence differs from selected checkout or tools')
  }
  const byName = new Map(report.observations.map(row => [row.name,row]))
  if (byName.size !== report.observations.length) throw new Error('duplicate Studio observation')
  const get = name => {
    const row = byName.get(name)
    if (!row || !digest(row.preview) || !digest(row.packet) || row.refused !== undefined) {
      throw new Error('missing successful Studio preview for ' + name)
    }
    return row
  }
  for (const name of ['default','quality','storage','compatibility','full','configured pair',
    'target override','Renderflow evidence','no publishing','saved target needs current selection']) get(name)
  const required = {
    'false sharing':'invalid_input','false loss':'invalid_input',cycle:'invalid_input',
    'retain incompatible subset':'usage','no target injection':'invalid_input',
    'stale receipt':'stale_plan','stale preview pin':'stale_plan','stale packet':'stale_plan',
    'approval mixing':'usage','inner preview tampering':'stale_plan',
  }
  for (const [name,code] of Object.entries(required)) {
    if (byName.get(name)?.refused !== code) throw new Error('missing Studio refusal for ' + name)
  }
  const audio = ['archive','listening','stream']
  const changed = {'new lock':['compact'], version:['compact'], configuration:['review','compact'],
    'membership only':[], 'effective profile':audio, source:audio}
  for (const [name,expected] of Object.entries(changed)) {
    if (!same(get(name).changed,expected)) throw new Error('unexpected invalidation for ' + name)
  }
  const verified = name => [...get(name).verified].sort()
  if (!same(get('new lock').new_outputs,['compact']) ||
      get('peak refusal').resources !== 'refused' || get('missing estimate').resources !== 'unknown' ||
      !same(verified('interrupted'),['archive','listening','lyrics']) ||
      !same(verified('owner supplied completion'),['archive','listening','lyrics','review']) ||
      !same(verified('missing'),['lyrics','review']) || !same(verified('damage'),['lyrics','review'])) {
    throw new Error('unexpected resource or recovery evidence')
  }
  for (const [first,again] of [['interrupted','recheck'],['owner supplied completion','replay']]) {
    if (!same({...get(first),name:again},get(again))) throw new Error('Studio replay changed')
  }
  return report
}
