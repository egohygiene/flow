import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {assetPlan, redirect, verifyAsset} from './assets.mjs'
const inventory = JSON.parse(readFileSync(new URL('../../docs/work/88/colocation/sources.json',import.meta.url)))
const items = assetPlan(inventory)
assert.equal(items.length,6)
assert.equal(items.reduce((n,x) => n+x.bytes,0),25244051)
for (const change of [
  r => r.releases.pop(),
  r => r.releases[0].assets[0].name = '../other',
  r => r.releases[0].assets[1].id = r.releases[0].assets[0].id,
  r => r.releases[0].assets[1].digest = 'sha256:' + '0'.repeat(64),
  r => r.releases[0].assets[2].bytes = 20000000,
  r => r.releases[0].prerelease = true,
]) {
  const copy = structuredClone(inventory)
  change(copy.repositories.find(r => r.name === 'optiflow'))
  assert.throws(() => assetPlan(copy),/asset|release/)
}
const pin = {name:'test',tag:'toy',bytes:3,digest:'sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad'}
verifyAsset(pin,Buffer.from('abc'))
assert.throws(() => verifyAsset(pin,Buffer.from('aBc')),/SHA-256/)
assert.throws(() => verifyAsset(pin,Buffer.from('ab')),/size/)
assert.equal(redirect('https://release-assets.githubusercontent.com/example').hostname,
  'release-assets.githubusercontent.com')
for (const target of ['http://objects.githubusercontent.com/path','https://other.invalid/',
  'https://objects.githubusercontent.com:8443/path','https://user@release-assets.githubusercontent.com/path']) {
  assert.throws(() => redirect(target),/storage host/)
}
