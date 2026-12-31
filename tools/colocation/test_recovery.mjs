import assert from 'node:assert/strict'
import {refs, refDigest, evaluate} from './recovery.mjs'

const a = 'a'.repeat(40), b = 'b'.repeat(40), c = 'c'.repeat(40)
const head = a + ' refs/heads/main\n'
const other = b + ' refs/heads/work/夢\n'
const tag = c + ' refs/tags/v1\n'
const mirror = refs(head + other + tag)
const bundle = refs(other + tag + head)
const record = {name:'flow', branch:'main', source_commit:a, tags:[{name:'v1',ref_sha:c}],
  recovery:{branch_count:2, tag_count:1, refs_sha256:refDigest(mirror)}}
const inspect = (source, pack, restored) => evaluate(record, source, pack, restored)
assert.equal(inspect(mirror, bundle, mirror).snapshot_matches, true)
assert.equal(inspect(mirror, bundle, mirror).ref_review_required, false)
assert.equal(refDigest(mirror), refDigest(bundle))
for (const bad of [head + head, head.trimEnd(), '', head.replace(a, 'bad'), head.replace(a, '0'.repeat(40)),
  ...['HEAD','refs/replace/main','refs/heads/.git','refs/heads/a//b','refs/heads/a..b',
    'refs/tags/a.lock','refs/heads/a b','refs/heads/x\\y','refs/heads/a[0]','refs/heads/a@{1}']
    .map(ref => a + ' ' + ref + '\n')]) {
  assert.throws(() => refs(bad))
}
const moved = refs(head.replace(a, b) + other + tag)
const missing = refs(head + tag)
const extra = refs(head + other + tag + c + ' refs/heads/followup\n')
assert.throws(() => inspect(mirror, missing, mirror))
assert.throws(() => inspect(mirror, bundle, moved))
assert.throws(() => inspect(mirror, bundle, extra))
assert.throws(() => inspect(extra, bundle, mirror))
assert.throws(() => inspect(moved, mirror, mirror))
for (const drift of [moved, extra, missing]) {
  assert.equal(inspect(drift, drift, drift).snapshot_matches, false)
  assert.equal(inspect(drift, drift, drift).ref_review_required, true)
}
for (const unsafe of [refs(other + tag), refs(head), refs(head + tag.replace(c, b))]) {
  assert.throws(() => inspect(unsafe, unsafe, unsafe))
}
console.log('Local recovery ref checks passed')
