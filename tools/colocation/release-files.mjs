// Preserve public release bytes without executing or extracting them.
import {lstatSync, mkdirSync, readFileSync, realpathSync, writeFileSync} from 'node:fs'
import {join, resolve} from 'node:path'
import {parseArgs} from 'node:util'
import {assetPlan, redirect, verifyAsset} from './assets.mjs'
import {freshDestination} from './storage.mjs'

const {values,tokens} = parseArgs({tokens:true,strict:true,allowPositionals:false,options:{
  'asset-root':{type:'string'}, 'download-public':{type:'boolean'},
}})
if (!values['asset-root'] || tokens.length !== Object.keys(values).length) throw new Error('supply --asset-root once')
const items = assetPlan(JSON.parse(readFileSync(new URL('../../docs/work/88/colocation/sources.json',import.meta.url))))
const download = values['download-public'] === true
const root = download ? freshDestination(values['asset-root']) : realpathSync(resolve(values['asset-root']))

async function retrieve(item) {
  let url = 'https://github.com/egohygiene/optiflow/releases/download/' + item.tag + '/' + item.name
  const signal = AbortSignal.timeout(180000)
  for (let step = 0; step <= 2; step++) {
    const response = await fetch(url,{signal,redirect:'manual',credentials:'omit',
      headers:{'Accept-Encoding':'identity'}})
    if ([301,302,303,307,308].includes(response.status)) {
      await response.body?.cancel()
      url = redirect(response.headers.get('location'))
      continue
    }
    if (response.status !== 200 || !response.body) throw new Error('asset unavailable')
    const chunks = []
    let size = 0
    for await (const part of response.body) {
      size += part.byteLength
      if (size > item.bytes) throw new Error('asset exceeds reviewed length')
      chunks.push(part)
    }
    return Buffer.concat(chunks,size)
  }
  throw new Error('too many asset redirects')
}

if (download) {
  for (const tag of new Set(items.map(a => a.tag))) mkdirSync(join(root,tag),{mode:0o700})
}
for (const item of items) {
  const path = join(root,item.tag,item.name)
  if (download) {
    let bytes
    try { bytes = await retrieve(item) } catch {
      // Signed redirect locations can contain temporary credentials.
      throw new Error('public download failed for ' + item.tag + '/' + item.name)
    }
    verifyAsset(item,bytes)
    writeFileSync(path,bytes,{flag:'wx',mode:0o600})
  }
  const stat = lstatSync(path)
  if (realpathSync(path) !== path || !stat.isFile() || stat.size !== item.bytes) {
    throw new Error('expected a regular release file of the recorded size')
  }
  verifyAsset(item,readFileSync(path))
}
const report = JSON.stringify({schema_version:'flow.preserved-release-files/v1',
  repository:'egohygiene/optiflow',assets:items,total_bytes:items.reduce((n,x) => n+x.bytes,0),
  verified_against_inventory:true,downloaded:download,extracted:false,executed:false,
  signatures_verified:false,release_qualified:false,cutover_authorized:false},null,2)
if (download) writeFileSync(join(root,'verified.json'),report + '\n',{flag:'wx',mode:0o600})
console.log(report)
