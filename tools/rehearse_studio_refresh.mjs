// Run only a locally built Flow binary, against disposable synthetic bytes.
import assert from 'node:assert/strict'
import {spawnSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {mkdirSync, mkdtempSync, readFileSync, realpathSync, readdirSync, renameSync,
  rmSync, writeFileSync} from 'node:fs'
import {arch, platform, release, tmpdir} from 'node:os'
import {join} from 'node:path'
import {addProcessor, checkFixture} from './studio_refresh_fixture.mjs'

const read = path => JSON.parse(readFileSync(path, 'utf8'))
const digest = bytes => createHash('sha256').update(bytes).digest('hex')
const sha = path => digest(readFileSync(path))
const sample = name => realpathSync('examples/publishing/' + name + '.json')
const base = read(sample('refresh'))
const fixture = checkFixture(base)
const zero = '0'.repeat(64)
const [binary, routeFile] = process.argv.slice(2)
if (binary === '--fixture-only') {
  const mutations = [
    v => { v.targets[1].source = 'listening' },
    v => { v.targets[6].source = 'absent' },
    v => { v.targets[1].id = 'review' },
    v => { v.observations[0].version = '0.1.1' },
    v => { v.observations[0].integrity.value = zero },
    v => { v.manifests[0].capabilities[0].effects.push('publish') },
    v => { v.targets[2].media_type = 'image/png' },
    v => { v.max_working_bytes = 344127 },
    v => { v.targets[3].profiles = [] },
  ]
  for (const mutate of mutations) {
    const changed = structuredClone(base)
    mutate(changed)
    assert.throws(() => checkFixture(changed))
  }
  console.log(JSON.stringify({...fixture, rejected:mutations.length, native:false}))
  process.exit(0)
}
assert(binary, 'supply a built Flow binary or --fixture-only')
const flow = realpathSync(binary)
const binaryHash = sha(flow)
const root = realpathSync(mkdtempSync(join(tmpdir(), 'Flow refresh ü ')))
const write = (file, data) => writeFileSync(file, data, {mode:0o600})
const doc = (file, value) => write(file, JSON.stringify(value))
const row = (p, id) => {
  const found = p.targets.find(r => r.id === id)
  assert(found, 'missing ' + id)
  return found
}
const observations = []
const tool = (program, args) => {
  const child = spawnSync(program, args, {encoding:'utf8', timeout:5000, shell:false})
  return child.status === 0 ? child.stdout.trim() : null
}

try {
  const work = read(sample('work'))
  const selected = join(root, 'work.json')
  const packet = join(root, 'refresh.json')
  const previous = join(root, 'previous.json')
  work.workspace = join(root, 'retained')
  mkdirSync(work.workspace, {mode:0o700})
  work.audio = join(root, 'mix example.wav')
  work.video = join(root, 'film.mp4')
  work.manual_srt = join(root, 'words.srt')
  // Opaque markers exercise file identity only, never codec or content QC.
  const inputs = [work.video, work.audio, work.manual_srt]
  for (const file of inputs) write(file, 'original ' + file.slice(root.length))
  const originals = inputs.map(sha)
  doc(selected, work)
  const save = result => write(previous, result.raw)
  function preview(name, value, options = {}) {
    doc(packet, value)
    const args = ['studio', '--preset', sample('studio'), '--work', selected,
      '--refresh', packet, '--expect-refresh-sha256', options.pin ?? sha(packet),
      '--format', 'json']
    if (options.profile !== null) args.push('--profile', options.profile ?? 'full')
    if (options.prior) args.push('--previous-refresh', previous,
      '--expect-previous-sha256', options.priorPin ?? sha(previous))
    if (options.targets) args.push('--targets', options.targets)
    args.push(...(options.extra ?? []))
    const proc = spawnSync(flow, args, {encoding:'utf8', shell:false,
      timeout:30000, maxBuffer:16 * 1024 * 1024})
    if (proc.error) throw proc.error
    assert.equal(proc.signal, null, name)
    const out = JSON.parse(proc.stdout)
    assert.equal(out.schema_version, 'flow.command-result/v1', name)
    assert.equal(out.command, 'studio', name)
    assert.equal(out.exit_code, proc.status, name)
    if (options.refusal) {
      assert.notEqual(proc.status, 0, name)
      assert.equal(out.result, null, name)
      assert.equal(out.diagnostics[0].code, options.refusal, name)
      observations.push({name, refused:options.refusal})
      return
    }
    assert.equal(proc.status, 0, JSON.stringify(out.diagnostics))
    assert.equal(out.outcome, 'complete')
    const p = out.result
    assert.equal(p.schema_version, 'flow.studio-refresh/v1')
    assert.equal(p.refresh_sha256, sha(packet))
    assert.equal(p.native_plan, null)
    for (const key of ['execution_authorized','approval_created','provider_invoked',
      'publication_authorized','release_qualified','overwrite_authorized']) assert.equal(p[key], false, key)
    assert.equal(p.automatic_retries, 0)
    assert(p.targets.every(t => t.reuse_authorized === false && t.execution_authorized === false))
    assert.match(p.preview_sha256, /^[a-f0-9]{64}$/)
    observations.push({name, packet:p.refresh_sha256, preview:p.preview_sha256,
      resources:p.resources.state, changed:p.changes.branches.new_or_changed,
      new_outputs:p.changes.newly_reachable, verified:Object.keys(p.verified_candidates)})
    return {raw:proc.stdout, p}
  }
  for (const [profile, expected] of Object.entries(fixture.memberships)) {
    const {p} = preview(profile, base, {profile})
    assert.deepEqual(p.evaluation_order.filter(id => row(p,id).selection === 'requested'), expected)
    assert.equal(row(p, 'compact').reason, 'unresolved_capability')
    assert.equal(row(p, 'lyrics').branch_change, 'unverified_input')
    assert.equal(row(p, 'timing').class, 'observation')
  }
  const defaults = {...base, selection_defaults:{profile:'storage', targets:['listening','stream']}}
  const saved = preview('configured pair', defaults, {profile:null}).p
  assert.equal(saved.profile, 'storage')
  assert.equal(saved.requested, 'listening,stream')
  assert.equal(saved.resources.peak_bytes, fixture.peak)
  assert.deepEqual(saved.selection_origin, {profile:'packet', targets:'packet'})
  assert.equal(row(saved, 'archive').selection, 'dependency')
  assert.equal(row(saved, 'listening').explicitly_selected, false)
  const override = preview('target override', defaults, {profile:null, targets:'stream'}).p
  assert.deepEqual(override.selection_origin, {profile:'packet', targets:'cli'})
  assert.equal(row(override, 'listening').included, false)
  preview('retain incompatible subset', defaults, {profile:'quality', refusal:'usage'})
  const malformed = {...base, selection_defaults:{profile:'storage', targets:['stream,listening']}}
  preview('no target injection', malformed, {targets:'timing', refusal:'invalid_input'})
  const pair = {profile:'storage', targets:'listening,stream'}
  const sizes = preview('shared audio', base, pair).p.resources
  assert.deepEqual([sizes.original_bytes, sizes.retained_bytes, sizes.peak_bytes, sizes.reachable_steps],
    [fixture.original, fixture.retained, fixture.peak, 3])
  const limited = {...base, max_working_bytes:fixture.peak - 1}
  assert.equal(preview('peak refusal', limited, pair).p.resources.state, 'refused')
  const noEstimate = structuredClone(base)
  delete row(noEstimate, 'archive').estimate
  const unknown = preview('missing estimate', noEstimate, pair).p.resources
  assert.equal(unknown.state, 'unknown')
  assert.equal(unknown.peak_bytes, null)
  if (routeFile) {
    const report = read(routeFile)
    const linked = {...base, renderflow:{targets:{mp3:'listening', opus:'stream'}, report}}
    const {p} = preview('Renderflow evidence', linked, pair)
    assert.equal(p.renderflow.avoided_steps, 1)
    assert.equal(p.renderflow.unique_steps, 3)
    assert(Math.abs(row(p, 'listening').route.evidence.cumulative_loss - 0.05) < 1e-6)
    report.avoided_steps++
    preview('false sharing', linked, {...pair, refusal:'invalid_input'})
    report.avoided_steps--
    report.routes[0].evidence.cumulative_loss = 0.75
    preview('false loss', linked, {...pair, refusal:'invalid_input'})
  }

  const observed = {...base, observe_inputs:true}
  const start = preview('initial pins', observed)
  save(start)
  const next = addProcessor(observed)
  const compared = {prior:true}
  const expanded = preview('new lock', next, compared)
  assert.deepEqual(expanded.p.changes.newly_reachable, ['compact'])
  assert.deepEqual(expanded.p.changes.branches.new_or_changed, ['compact'])
  assert.equal(expanded.p.changes.branches.unchanged.length, 6)
  assert.equal(row(expanded.p, 'compact').recovery, 'select_before_use')
  const narrowed = preview('narrow explicitly', next, {...compared, targets:'compact'}).p
  assert.equal(row(narrowed, 'compact').explicitly_selected, true)
  assert.equal(row(narrowed, 'review').selection, 'dependency')
  assert.equal(row(narrowed, 'archive').state, 'excluded')
  const external = structuredClone(next)
  external.manifests[1].capabilities[0].effects.push('publish')
  external.manifests[1].requested_permissions.publish = true
  external.lock.extensions[1].granted_permissions.publish = true
  const blocked = row(preview('no publishing', external, compared).p, 'compact')
  assert.equal(blocked.available, false)
  assert.equal(blocked.class, 'external_action')
  const preference = {...next, selection_defaults:{profile:'storage', targets:['compact']}}
  const suggested = preview('saved target needs current selection', preference, {...compared, profile:null}).p
  assert.equal(row(suggested, 'compact').recovery, 'select_before_use')
  assert.equal(row(suggested, 'compact').explicitly_selected, false)
  save(expanded)
  function affected(name, v, expected, opts = {}) {
    const {p} = preview(name, v, {...compared, ...opts})
    assert.deepEqual(p.changes.branches.new_or_changed, expected, name)
  }
  const updated = structuredClone(next)
  for (const x of [updated.manifests[1], updated.observations[1], updated.lock.extensions[1]]) {
    x.version = '0.1.1'
  }
  affected('version', updated, ['compact'])
  const configured = structuredClone(next)
  row(configured, 'review').configuration = {quality:21}
  affected('configuration', configured, ['review','compact'])
  const tuned = structuredClone(next)
  row(tuned, 'archive').profile_configuration = {quality:{compression:7}}
  affected('membership only', tuned, [], {profile:'default'})
  affected('effective profile', tuned, ['archive','listening','stream'], {profile:'quality'})
  const alternate = join(root, 'alternate.wav')
  write(alternate, 'different synthetic audio')
  doc(selected, {...work, audio:alternate})
  affected('source', next, ['archive','listening','stream'])
  doc(selected, work)

  const bound = (id, outcome) => ({
    preview_sha256:expanded.p.preview_sha256,
    branch_sha256:row(expanded.p, id).branch_sha256, outcome,
  })
  const output = (id, source) => {
    const path = join(work.workspace, id + ' ü.out')
    write(path, 'synthetic ' + id)
    return bound(id, {status:'completed', path, byte_count:readFileSync(path).length,
      sha256:sha(path), input_sha256:sha(source)})
  }
  const archive = output('archive', work.audio)
  const listening = output('listening', archive.outcome.path)
  const lyrics = output('lyrics', work.manual_srt)
  const receipts = {archive, listening, lyrics, review:bound('review', {status:'interrupted'})}
  const resumed = {...next, receipts}
  const expected = ['archive','listening','lyrics']
  const retained = () => readdirSync(work.workspace).sort().map(name =>
    [name, sha(join(work.workspace, name))])
  const initial = retained()
  const checked = preview('interrupted', resumed, compared)
  assert.deepEqual(Object.keys(checked.p.verified_candidates).sort(), expected)
  assert.equal(row(checked.p, 'review').recovery, 'inspect_interruption')
  assert.deepEqual(preview('recheck', resumed, compared).p, checked.p)
  assert.deepEqual(retained(), initial)
  const complete = {...next, receipts:{...receipts, review:output('review', work.video)}}
  const recovered = preview('owner supplied completion', complete, compared)
  assert.equal(row(recovered.p, 'review').recovery, 'verified_candidate')
  const completed = retained()
  assert.deepEqual(preview('replay', complete, compared).p, recovered.p)
  assert.deepEqual(retained(), completed)
  const moved = join(root, 'held')
  renameSync(archive.outcome.path, moved)
  const missing = preview('missing', complete, compared)
  assert.equal(row(missing.p, 'archive').recovery, 'missing_output')
  assert.equal(row(missing.p, 'listening').recovery, 'waiting_for_verified_parent')
  write(archive.outcome.path, 'Synthetic archive') // equal byte count, different digest
  const damage = preview('damage', complete, compared)
  assert.equal(row(damage.p, 'archive').recovery, 'output_mismatch')
  assert.equal(row(damage.p, 'listening').recovery, 'waiting_for_verified_parent')
  assert.equal(row(damage.p, 'lyrics').recovery, 'verified_candidate')
  assert.equal(readFileSync(archive.outcome.path, 'utf8'), 'Synthetic archive')
  rmSync(archive.outcome.path)
  renameSync(moved, archive.outcome.path)
  const drift = structuredClone(complete)
  drift.receipts.archive.branch_sha256 = zero
  preview('stale receipt', drift, {...compared, refusal:'stale_plan'})
  preview('stale preview pin', next, {...compared, priorPin:zero, refusal:'stale_plan'})
  preview('stale packet', next, {pin:zero, refusal:'stale_plan'})
  preview('approval mixing', next, {extra:['--expect-plan-sha256', zero], refusal:'usage'})
  const cycle = structuredClone(next)
  row(cycle, 'review').source = 'compact'
  preview('cycle', cycle, {profile:'default', refusal:'invalid_input'})
  const altered = read(previous)
  altered.result.targets[0].included = false
  doc(previous, altered)
  preview('inner preview tampering', next, {...compared, refusal:'stale_plan'})
  assert.deepEqual(inputs.map(sha), originals)
  assert.deepEqual(retained(), completed)
  assert.equal(sha(flow), binaryHash)
  const git = (...args) => tool('git', args)
  const version = JSON.parse(tool(flow, ['version','--format','json']))
  assert.equal(version.result.package, base.lock.flow_version)
  const peer = routeFile && process.env.REFRESH_RENDERFLOW
  const report = {
    schema_version:'flow.studio-refresh-rehearsal/v1',
    kind:'local_cli_synthetic_bytes', host:{platform:platform(), release:release(), arch:arch()},
    source:git('rev-parse','HEAD'), clean:git('status','--porcelain') === '',
    versions:{node:process.version, rust:tool('rustc',['--version']), cargo:tool('cargo',['--version']),
      flow:version.result.package},
    renderflow_source:peer ? git('-C', peer, 'rev-parse','HEAD') : null,
    renderflow_clean:peer ? git('-C', peer, 'status','--porcelain') === '' : null,
    binary_sha256:binaryHash, fixture_sha256:sha(sample('refresh')),
    renderflow_report_sha256:routeFile ? sha(routeFile) : null,
    fixture, observations, originals_preserved:true, provider_invoked:false, release_qualified:false,
    skipped:[...(!routeFile ? ['Renderflow route import'] : []), 'real media', 'native providers',
      'physical interruption', 'installed cohort', 'publication', 'release'],
  }
  console.log(JSON.stringify(report, null, 2))
} finally {
  rmSync(root, {recursive:true, force:true})
}
