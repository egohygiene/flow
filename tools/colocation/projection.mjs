// Compare Git entries. Never follow a filesystem link or read blob contents.
const destinations = new Map([
  ['flow','.'], ['renderflow','projects/renderflow'],
  ['optiflow','projects/optiflow'], ['aniflow','projects/aniflow'],
])
const oid = value => typeof value === 'string' && /^[0-9a-f]{40}$/.test(value)
const fold = name => name.normalize('NFD').toLowerCase()

// git ls-tree --full-tree -r -l -z <commit>
export function parseListing(list) {
  if (typeof list !== 'string' || !list.endsWith('\0')) throw new Error('truncated Git listing')
  return list.slice(0, -1).split('\0').map(line => {
    const match = /^(\d{6}) (blob|commit) ([a-f0-9]{40}) +(-|\d+)\t([\s\S]+)$/.exec(line)
    if (!match) throw new Error('malformed Git entry')
    const [, mode, type, sha, length, path] = match
    if ((type === 'commit') !== (length === '-')) throw new Error('invalid gitlink size')
    return {path, mode, type, sha, size:length === '-' ? 0 : Number(length)}
  })
}

function validateEntry(file) {
  if (typeof file.path !== 'string' || /[\x00-\x1f\\:]/.test(file.path) ||
      file.path.split('/').some(part => !part || part === '.' || part === '..' ||
        fold(part) === '.git' || /[ .]$/.test(part))) throw new Error('unsafe source path')
  if (!oid(file.sha) || !Number.isSafeInteger(file.size) || file.size < 0 ||
      !(file.type === 'commit' ? file.mode === '160000' && file.size === 0 :
        file.type === 'blob' && ['100644','100755'].includes(file.mode))) {
    throw new Error('unexpected type, object or mode at ' + file.path)
  }
}

function reserve(paths, path) {
  const parts = path.split('/')
  let name = ''
  for (let i = 0; i < parts.length; i++) {
    name += (i === 0 ? '' : '/') + parts[i]
    const key = fold(name)
    const old = paths.get(key)
    const file = i === parts.length - 1
    if (old && (file || old.file || old.name !== name)) throw new Error('path collision at ' + name)
    paths.set(key, {name,file})
  }
}

export function project(inventory, sources) {
  if (inventory.schema_version !== 'flow.source-preservation/v1' ||
      inventory.transfer_authorized !== false || inventory.repositories.length !== destinations.size ||
      new Set(inventory.repositories.map(r => r.name)).size !== destinations.size ||
      Object.keys(sources).length !== destinations.size) throw new Error('expected four reviewed sources')
  const seen = new Map()
  const entries = []
  for (const repo of inventory.repositories) {
    const src = sources[repo.name]
    if (!destinations.has(repo.name) || repo.destination !== destinations.get(repo.name) ||
        repo.repository !== 'egohygiene/' + repo.name || !src || !oid(src.commit) || !oid(src.tree) ||
        src.commit !== repo.source_commit || src.tree !== repo.source_tree) {
      throw new Error('unexpected origin, revision or prefix for ' + repo.name)
    }
    const prefix = repo.name === 'flow' ? '' : repo.destination + '/'
    const counts = {entries:0, bytes:0, executable:0, links:0, gitlinks:0}
    for (const file of src.entries) {
      validateEntry(file)
      if (repo.name === 'flow' && /^(projects(?:\/|$)|\.gitmodules$)/i.test(file.path)) {
        throw new Error('occupied import root')
      }
      const path = prefix + file.path
      reserve(seen, path)
      if (file.mode === '160000') {
        if (repo.name !== 'optiflow' || file.path !== 'identity' ||
            repo.gitlinks.length !== 1 || repo.gitlinks[0].path !== file.path ||
            file.sha !== repo.gitlinks[0].source_commit ||
            repo.gitlinks[0].url !== 'https://github.com/egohygiene/identity.git') {
          throw new Error('unexpected submodule')
        }
        counts.gitlinks++
      }
      counts.entries++
      counts.bytes += file.size
      if (file.mode === '100755') counts.executable++
      entries.push({origin:repo.name, source:file.path, path, mode:file.mode,
        type:file.type, sha:file.sha, size:file.size})
    }
    if (counts.gitlinks !== repo.gitlinks.length ||
        Object.keys(counts).some(k => counts[k] !== repo.counts[k])) {
      throw new Error('source counts changed for ' + repo.name)
    }
  }
  return entries.sort((a,b) => a.path < b.path ? -1 : a.path === b.path ? 0 : 1)
}

export function verifyProjection(entries, candidate) {
  const left = new Map(entries.map(e => [e.path, e]))
  if (left.size !== entries.length) throw new Error('duplicate projected path')
  for (const file of candidate) {
    validateEntry(file)
    const expected = left.get(file.path)
    if (!expected || ['mode','type','sha','size'].some(key => expected[key] !== file[key])) {
      throw new Error('changed, duplicate or extra path ' + file.path)
    }
    left.delete(file.path)
  }
  if (left.size) throw new Error('missing path ' + left.keys().next().value)
  return {verified_entries:entries.length, bytes:entries.reduce((n,e) => n+e.size, 0),
    executable:entries.filter(e => e.mode === '100755').length,
    gitlinks:entries.filter(e => e.mode === '160000').map(e => e.path),
    submodules_initialized:false, adoption_authorized:false}
}

// A recursive leaf listing alone cannot distinguish every tree structure.
// Pin both assembled Git trees independently of the source checkout.
export function verifyTrees(projection, projects, root) {
  if (!oid(projects) || !oid(root) || projects === root ||
      projection?.projects_tree !== projects || projection?.root_tree !== root) {
    throw new Error('assembled Git trees differ from the reviewed layout')
  }
}

// Check the consumer-relative declaration before proposing a second,
// root-relative registration. Do not edit the consumer or initialize it.
export function identityOverlay(inventory, lock, declaration, registration, blob, tree) {
  const proposal = inventory.identity_proposal
  const link = inventory.repositories.find(r => r.name === 'optiflow').gitlinks[0]
  const url = 'https://github.com/egohygiene/identity.git'
  const path = 'projects/optiflow/identity'
  if (proposal?.adoption_authorized !== false || !oid(blob) || !oid(tree) ||
      proposal.registration_blob !== blob || proposal.root_tree !== tree ||
      inventory.projection.root_tree === tree) throw new Error('unreviewed Identity overlay')
  if (link?.path !== 'identity' || link.url !== url || !oid(link.source_commit) ||
      lock.schema !== 'identity.consumer-lock/v1' || lock.consumer !== 'egohygiene/optiflow' ||
      lock.repository !== 'egohygiene/identity' || lock.revision_kind !== 'git-commit' ||
      lock.revision !== link.source_commit || lock.url !== url || lock.path !== link.path) {
    throw new Error('consumer lock differs from Identity pin')
  }
  if (declaration !== '[submodule "identity"]\n\tpath = identity\n\turl = ' + url + '\n' ||
      registration !== '[submodule "optiflow-identity"]\n\tpath = ' + path +
        '\n\turl = ' + url + '\n\tupdate = none\n') {
    throw new Error('unexpected Identity registration')
  }
  return {path:'.gitmodules',mode:'100644',type:'blob',sha:blob,size:registration.length}
}
