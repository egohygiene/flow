// Compare the bytes actually retained, even if two packs advertise the same refs.
import {createHash} from 'node:crypto'
import {createReadStream, lstatSync, realpathSync} from 'node:fs'

export function bundleStat(file) {
  const stat = lstatSync(file,{bigint:true})
  if (!stat.isFile() || stat.size === 0n || realpathSync(file) !== file) {
    throw new Error('expected an ordinary nonempty bundle')
  }
  return stat
}

export async function bundleIdentity(file, initial = bundleStat(file)) {
  const hash = createHash('sha256')
  let bytes = 0n
  for await (const chunk of createReadStream(file)) {
    bytes += BigInt(chunk.byteLength)
    hash.update(chunk)
  }
  const final = bundleStat(file)
  if (bytes !== initial.size ||
      !['dev','ino','size','mtimeNs','ctimeNs'].every(key => final[key] === initial[key])) {
    throw new Error('bundle changed while reading')
  }
  return {bundle_bytes:bytes.toString(),bundle_sha256:hash.digest('hex')}
}
