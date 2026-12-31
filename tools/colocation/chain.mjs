// Compare the separately recorded stages of a private migration rehearsal.
const hash = s => typeof s === 'string' && /^[0-9a-f]{64}$/.test(s)
const names = ['flow','renderflow','optiflow','aniflow']

export function checkRestore(inventory, capture, restore, status) {
  const observed = capture.observations
  const withBytes = capture.schema_version === 'flow.public-git-capture/v2'
  if ((!withBytes && capture.schema_version !== 'flow.public-git-capture/v1') ||
      capture.cutover_authorized !== false || !Array.isArray(observed) || observed.length !== 5 ||
      restore.schema_version !== 'flow.local-restore/v1' || restore.retained_pinned_sources !== true ||
      restore.cutover_authorized !== false || restore.cleanup_authorized !== false ||
      restore.gitlink_contents_verified !== true || restore.submodules_initialized !== false ||
      !Array.isArray(restore.reports) || restore.reports.length !== 4) {
    throw new Error('incomplete source or asset restore')
  }
  const drift = []
  for (const [index,name] of [...names,'identity'].entries()) {
    const asset = name === 'identity'
    const repo = asset ? inventory.repositories.find(r => r.name === 'optiflow').gitlinks[0]
      : inventory.repositories.find(r => r.name === name)
    const row = asset ? restore.identity_backup : restore.reports[index]
    const atCapture = observed[index]
    if (atCapture?.name !== name || row?.name !== name || !repo ||
        !hash(row.refs_sha256) || !hash(row.bundle_sha256) || row.local_restore_verified !== true ||
        row.refs_sha256 !== atCapture.refs_sha256 || row.main !== atCapture.main ||
        row.pinned !== repo.source_commit || row.pinned_tree !== repo.source_tree ||
        typeof row.bundle_bytes !== 'string' || !/^[1-9]\d*$/.test(row.bundle_bytes) ||
        (asset ? row.pinned_checkout !== undefined :
          row.pinned_checkout !== row.pinned || row.branch_count + row.tag_count !== atCapture.heads_and_tags)) {
      throw new Error('capture or pin differs from restore for ' + name)
    }
    // A legacy capture attests only to refs. Never silently downgrade a
    // partially populated receipt or skip the separate Identity bundle.
    if (withBytes ? (atCapture.bundle_bytes !== row.bundle_bytes ||
                     atCapture.bundle_sha256 !== row.bundle_sha256) :
        ('bundle_bytes' in atCapture || 'bundle_sha256' in atCapture)) {
      throw new Error('bundle differs from capture for ' + name)
    }
    if (asset) continue
    const current = row.main === row.pinned && row.refs_sha256 === repo.recovery.refs_sha256 &&
      row.branch_count === repo.recovery.branch_count && row.tag_count === repo.recovery.tag_count
    if (row.snapshot_matches !== current || row.ref_review_required !== !current) {
      throw new Error('inconsistent branch review for ' + name)
    }
    if (!current) drift.push(name)
  }
  if (restore.snapshot_matches !== !drift.length || status !== (drift.length ? 3 : 0)) {
    throw new Error('restore status disagrees with snapshot')
  }
  return {drift, captured_bundle_bytes_verified:withBytes}
}

export function checkCheckout(inventory, report, previous) {
  const {candidate} = report
  const entries = inventory.repositories.reduce((total,r) => total + r.counts.entries,0)
  if (report.schema_version !== 'flow.layout-rehearsal/v2' ||
      report.local_rehearsal_only !== true || report.transfer_authorized !== false ||
      report.commits_created !== (previous ? 0 : 1) || report.source_imported !== !previous ||
      report.head_drift?.length !== 0 || candidate?.adoption_authorized !== false ||
      !/^[a-f0-9]{40}$/.test(candidate.head) || candidate.parents?.length !== 4 ||
      candidate.tree !== inventory.projection.root_tree || report.parity?.temporary_tree !== candidate.tree ||
      candidate.parity?.verified_entries !== entries || candidate.parity.submodules_initialized !== false ||
      candidate.parity.gitlinks?.length !== 1 || candidate.parity.gitlinks[0] !== 'projects/optiflow/identity' ||
      names.some((name,i) => candidate.parents[i] !== inventory.repositories.find(r => r.name === name).source_commit) ||
      (previous && JSON.stringify(candidate) !== JSON.stringify(previous.candidate))) {
    throw new Error('checkout differs from reviewed import')
  }
}
