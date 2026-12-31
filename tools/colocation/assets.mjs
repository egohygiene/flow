import {createHash} from 'node:crypto'

// Keep this list finite. New releases and asset sets need an explicit review.
export function assetPlan(inventory) {
  const repo = inventory.repositories.find(r => r.name === 'optiflow')
  const tags = ['v0.1.0','v0.1.1']
  if (inventory.repositories.length !== 4 || repo?.repository !== 'egohygiene/optiflow' ||
      repo.releases.length !== tags.length ||
      inventory.repositories.some(r => r !== repo && r.releases.length)) {
    throw new Error('release set needs review')
  }
  const ids = new Set()
  return tags.flatMap(tag => {
    const release = repo.releases.find(r => r.tag === tag)
    const source = repo.tags.find(t => t.name === tag)
    const names = ['binary-' + tag + '.tar.gz','release-asset.sha256','release-evidence.json']
    if (!source || !/^[a-f0-9]{40}$/.test(source.commit) || release?.prerelease !== false ||
        release.assets.length !== names.length) throw new Error('unexpected release or tag')
    const selected = names.map(name => {
      const a = release.assets.find(x => x.name === name)
      if (!a || !Number.isSafeInteger(a.id) || a.id < 1 || ids.has(a.id) ||
          !Number.isSafeInteger(a.bytes) || a.bytes < 1 || a.bytes > 16 * 1024 * 1024 ||
          !/^sha256:[a-f0-9]{64}$/.test(a.digest)) throw new Error('unreviewed asset in ' + tag)
      ids.add(a.id)
      return {tag,commit:source.commit,name,id:a.id,bytes:a.bytes,digest:a.digest}
    })
    // Compare the stored checksum file identity independently of a download.
    const expected = selected[0].digest.slice(7) + '  ' + names[0] + '\n'
    verifyAsset(selected[1],Buffer.from(expected))
    return selected
  })
}

export function verifyAsset(item, bytes) {
  if (bytes.length !== item.bytes || 'sha256:' + createHash('sha256').update(bytes).digest('hex') !== item.digest) {
    throw new Error('wrong asset size or SHA-256 for ' + item.tag + '/' + item.name)
  }
}

export function redirect(location) {
  const target = new URL(location)
  if (target.protocol !== 'https:' || target.port || target.username || target.password ||
      !['release-assets.githubusercontent.com','objects.githubusercontent.com',
        'github-releases.githubusercontent.com'].includes(target.hostname)) {
    throw new Error('unexpected release storage host')
  }
  return target
}
