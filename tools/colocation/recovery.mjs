// Match public branch/tag identities without writing their names to a report.
import {createHash} from 'node:crypto'

export function refs(text) {
  if (typeof text !== 'string' || !text.endsWith('\n')) throw new Error('incomplete ref listing')
  const out = new Map()
  for (const line of text.slice(0, -1).split('\n')) {
    const m = /^([0-9a-f]{40}) (refs\/(?:heads|tags)\/[^\s]+)$/.exec(line)
    if (!m || /^0+$/.test(m[1])) throw new Error('expected a direct branch or tag')
    const name = m[2]
    if (/[\x00-\x20\x7f~^:?*[\]\\"]/.test(name) || name.includes('..') || name.includes('@{') ||
        name.endsWith('.') || name.split('/').some(p => !p || p.startsWith('.') || p.endsWith('.lock')) ||
        out.has(name)) throw new Error('unsafe or duplicate ref')
    out.set(name, m[1])
  }
  return out
}

export function refDigest(entries) {
  const hash = createHash('sha256')
  const names = [...entries.keys()].sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)))
  for (const name of names) hash.update(name + ' ' + entries.get(name) + '\n')
  return hash.digest('hex')
}

export function sameRefs(left, right) {
  if (left.size !== right.size || [...left].some(([key, oid]) => right.get(key) !== oid)) {
    throw new Error('branch or tag differs between mirror, bundle or restore')
  }
}

export function evaluate(repo, mirror, bundle, restored) {
  sameRefs(mirror, bundle)
  sameRefs(mirror, restored)
  const head = restored.get('refs/heads/' + repo.branch)
  if (!head) throw new Error('missing default branch')
  for (const tag of repo.tags) {
    if (restored.get('refs/tags/' + tag.name) !== tag.ref_sha) throw new Error('pinned tag moved')
  }
  const branches = [...restored.keys()].filter(k => k.startsWith('refs/heads/')).length
  const tags = restored.size - branches
  const digest = refDigest(restored)
  const record = repo.recovery
  const matches = head === repo.source_commit && digest === record.refs_sha256 &&
    branches === record.branch_count && tags === record.tag_count
  return {name:repo.name, main:head, pinned:repo.source_commit, branch_count:branches, tag_count:tags,
    refs_sha256:digest, snapshot_matches:matches, ref_review_required:!matches}
}

// git rev-list --branches --tags in the restored object store. A renamed
// or advanced ref may still retain an older commit. An equal tree alone
// cannot preserve its history.
export function reviewHistory(recovery, history) {
  const groups = ['merged_pr_with_matching_head','other_matching_tree','distinct_tree']
  const oid = id => typeof id === 'string' && /^[0-9a-f]{40}$/.test(id) && !/^0+$/.test(id)
  const expected = new Set()
  const counts = recovery.non_default_disposition
  const pins = recovery.retained_tips
  if (!pins || Object.keys(pins).length !== groups.length ||
      !Number.isSafeInteger(counts?.in_main_history) || counts.in_main_history < 0) {
    throw new Error('missing retained history inventory')
  }
  for (const group of groups) {
    const list = pins[group]
    if (!Array.isArray(list) || list.length !== counts[group]) {
      throw new Error('retained history count changed')
    }
    for (const id of list) {
      if (!oid(id) || expected.has(id)) throw new Error('invalid or duplicate retained tip')
      expected.add(id)
    }
  }
  if (expected.size + counts.in_main_history + 1 !== recovery.branch_count) {
    throw new Error('incomplete branch disposition')
  }
  if (typeof history !== 'string' || !history.endsWith('\n')) throw new Error('incomplete Git history')
  const commits = history.slice(0,-1).split('\n')
  if (!commits.every(oid)) throw new Error('invalid Git history')
  const reachable = new Set(commits)
  const missing = [...expected].filter(id => !reachable.has(id))
  return {expected:expected.size, reachable:expected.size - missing.length, missing}
}
