// Synthetic expectations for the checked-in example, independent of the CLI.
// This is not a general resolver. Never use it to authorize a processor.
const copy = value => JSON.parse(JSON.stringify(value))
const requireThat = (ok, label) => { if (!ok) throw new Error(label) }

export function addProcessor(base) {
  const next = copy(base)
  const extension_id = 'org.egohygiene.synthetic-compact'
  const capability_id = 'renderflow/compact'
  const integrity = {algorithm: 'sha256', value: '2'.repeat(64)}
  const identity = {extension_id, integrity}
  const template = next.manifests[0]
  const video = template.capabilities.find(c => c.capability_id === 'renderflow/review')
  requireThat(video?.produces.includes('video/mp4'), 'review fixture')
  next.manifests.push({
    ...copy(template), ...identity, domain_ownership: ['renderflow'],
    capabilities: [{...copy(video), capability_id, configuration_schema: 'synthetic.compact/v1'}],
    observer_hooks: [], transform_hooks: [],
  })
  next.observations.push({...copy(next.observations[0]), ...identity})
  next.lock.lock_id = 'lock:synthetic-compact'
  next.lock.extensions.push({
    ...copy(next.lock.extensions[0]), ...identity, precedence: 101,
    discovery: {kind: 'configured-path', location: 'fixtures/synthetic-compact'},
  })
  next.lock.capability_resolution.push({
    capability_id, ordered_extensions: [extension_id], fallback: 'before-effects',
  })
  return next
}

export function checkFixture(base) {
  const roots = {video:'video/mp4', audio:'audio/wav', manual_srt:'application/x-subrip'}
  const map = new Map(base.targets.map(t => [t.id, t]))
  requireThat(map.size === 7 && map.size === base.targets.length, 'finite unique targets')
  const order = []
  const pending = new Set(map.keys())
  while (pending.size) {
    const next = [...pending].sort().find(id =>
      Object.hasOwn(roots, map.get(id).source) || order.includes(map.get(id).source))
    requireThat(next, 'cyclic or missing source')
    pending.delete(next)
    order.push(next)
  }
  function reachable(packet) {
    const found = []
    for (const id of order) {
      const t = map.get(id)
      const input = roots[t.source] ?? (found.includes(t.source) && map.get(t.source).media_type)
      const policy = packet.lock.capability_resolution.find(c => c.capability_id === t.capability)
      if (!policy) continue
      const [provider] = policy.ordered_extensions
      const select = items => items.find(c => c.extension_id === provider)
      const m = select(packet.manifests)
      const locked = select(packet.lock.extensions)
      const observed = select(packet.observations)
      requireThat(m && locked?.enabled && observed?.available &&
        [locked, observed].every(v => v.version === m.version &&
          v.integrity.value === m.integrity.value && v.publisher_id === m.publisher.id),
        'fixture identity drift')
      const c = m.capabilities.find(c => c.capability_id === t.capability)
      requireThat(input && c?.domain === t.domain && c.produces.includes(t.media_type) &&
        c.accepts.some(a => a === input || a === input.split('/')[0] + '/*') &&
        c.effects.every(e => ['filesystem-read','filesystem-write','subprocess'].includes(e)),
        'unexpected media or effect')
      found.push(id)
    }
    return found
  }
  const before = reachable(base)
  const after = reachable(addProcessor(base))
  const gained = after.filter(id => !before.includes(id))
  requireThat(before.length === 6 && gained.join(',') === 'compact', 'expected one new output')
  const memberships = {}
  for (const profile of ['default','quality','storage','compatibility','full']) {
    memberships[profile] = order.filter(id => profile === 'full' ||
      (map.get(id).profiles ?? ['default']).includes(profile))
  }
  requireThat(memberships.default.join(',') === 'archive,lyrics,timing' &&
    memberships.quality.join(',') === 'archive,review' &&
    memberships.storage.join(',') === 'listening,compact,stream' &&
    memberships.compatibility.join(',') === 'listening,lyrics,compact', 'profile membership')
  const paths = ['listening','stream'].map(id => {
    const path = []
    while (map.has(id)) { path.unshift(id); id = map.get(id).source }
    requireThat(id === 'audio', 'audio root')
    return path
  })
  const unique = new Set(paths.flat())
  const original = Object.values(base.original_bytes).reduce((a, b) => a + b, 0)
  let retained = original
  let peak = original
  for (const id of order.filter(id => unique.has(id))) {
    const estimate = map.get(id).estimate
    retained += estimate.output_bytes
    peak = Math.max(peak, retained + estimate.scratch_bytes)
  }
  const avoided = paths.flat().length - unique.size
  requireThat(original === 248128 && retained === 296628 && peak === 344128 &&
    avoided === 1 && peak <= base.max_working_bytes, 'storage model')
  return {kind: 'synthetic_fixture_only', gained, memberships, original, retained, peak, avoided}
}
