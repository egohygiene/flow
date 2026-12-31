import assert from 'node:assert/strict'
import {verifyCandidate} from './candidate.mjs'

const head = 'a'.repeat(40)
const expectedTree = 'b'.repeat(40)
const parents = ['1','2','3','4'].map(c => c.repeat(40))
const mapping = [{path:'projects/aniflow/test µ',mode:'100755',type:'blob',sha:'c'.repeat(40),size:42}]
const answers = {
  'rev-parse --is-shallow-repository':'false\n',
  'rev-parse --verify HEAD^{commit}':head + '\n',
  ['rev-list --parents --max-count=1 ' + head]:[head,...parents].join(' ') + '\n',
  ['rev-parse --verify ' + head + '^{tree}']:expectedTree + '\n',
  'ls-tree':'100755 blob ' + mapping[0].sha + ' 42\t' + mapping[0].path + '\0',
  'ls-files':'H ' + mapping[0].path + '\0',
  status:'',
}
function verify(overrides = {}, priorHead) {
  const responses = {...answers,...overrides}
  const git = (...args) => {
    const key = args.join(' ')
    const value = responses[key] ?? responses[args[0]]
    if (typeof value === 'function') return value()
    if (typeof value !== 'string') throw new Error('unexpected Git call ' + key)
    return value
  }
  return verifyCandidate({git, mapping, expectedTree, parents, priorHead})
}
const result = verify()
assert.equal(result.parity.verified_entries,1)
assert.equal(result.head,head)
assert.equal(result.adoption_authorized,false)
assert.throws(() => verify({},expectedTree), /HEAD changed/)
assert.throws(() => verify({'rev-parse --is-shallow-repository':'true\n'}), /full history/)
const history = 'rev-list --parents --max-count=1 ' + head
assert.throws(() => verify({[history]:[head,...parents.slice(1)].join(' ')}), /four reviewed/)
assert.throws(() => verify({[history]:[head,...parents.slice().reverse()].join(' ')}), /four reviewed/)
assert.throws(() => verify({['rev-parse --verify ' + head + '^{tree}']:head}), /tree differs/)
assert.throws(() => verify({'ls-tree':answers['ls-tree'].replace('100755','100644')}), /changed/)
for (const flag of ['S','h','s','M']) {
  assert.throws(() => verify({'ls-files':flag + ' path\0'}), /index/)
}
for (const status of ['!! ignored\0','?? untracked\0',' M modified\0','A  staged\0']) {
  assert.throws(() => verify({status}), /clean checkout/)
}
let read = 0
assert.throws(() => verify({'rev-parse --verify HEAD^{commit}':() => read++ ? expectedTree : head}),
  /changed during verification/)
