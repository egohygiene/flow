// Apply to Cargo metadata --no-deps from each owning workspace. Input paths
// are relative to that owner, normalized by the local filesystem adapter.
const internal = new Map([
  ['renderflow-api', 'renderflow'],
  ['renderflow-cli', 'renderflow'],
  ['renderflow-plugin-sdk', 'renderflow'],
  ['optiflow-fuzz', 'optiflow'],
])

export function checkBoundaries(inventory, packages) {
  const owners = new Map()
  for (const repo of inventory.repositories) {
    for (const item of repo.cargo.manifests) {
      if (!item.package) continue // virtual workspace
      if (owners.has(item.package)) throw new Error('duplicate package identity')
      owners.set(item.package, {...item, owner:repo.name})
    }
  }
  const seen = new Set()
  const edges = []
  for (const pkg of packages) {
    const source = owners.get(pkg.name)
    if (!source || source.owner !== pkg.owner || source.path !== pkg.manifest ||
        source.version !== pkg.version || seen.has(pkg.name)) {
      throw new Error('unexpected, duplicate or moved package ' + pkg.name)
    }
    seen.add(pkg.name)
    let linked = false
    for (const dep of pkg.dependencies) {
      // Cargo exposes the actual package name even when the consumer renames it.
      const dest = owners.get(dep.name)
      if (dep.source?.startsWith('git+')) throw new Error('unreviewed Git dependency')
      if (dep.path != null) {
        if (!dest || dest.owner !== source.owner || internal.get(pkg.name) !== dep.name ||
            dep.path !== dest.path || dep.source != null) {
          throw new Error('unreviewed path from ' + pkg.name + ' to ' + dep.name)
        }
        linked = true
        edges.push(pkg.name + ' -> ' + dep.name)
      } else if (typeof dep.source !== 'string' || !/^(?:registry|sparse)\+.+/.test(dep.source)) {
        throw new Error('missing or unsupported dependency source')
      } else if (dest) {
        // A future released adapter requires a deliberate baseline update.
        throw new Error('unexpected suite package dependency ' + dep.name)
      }
    }
    if (internal.has(pkg.name) && !linked) throw new Error('missing own-library path ' + pkg.name)
  }
  if (seen.size !== owners.size) throw new Error('incomplete Cargo package inventory')
  return {packages:[...seen].sort(), owner_paths:[...new Set(edges)].sort()}
}

export function checkCompiler(repo, output) {
  const found = /^rustc (\d+)\.(\d+)\.(\d+)(?:\s|$)/.exec(output)
  const min = /^(\d+)\.(\d+)$/.exec(repo.cargo.rust_minimum)
  if (!found || !min || Number(found[1]) !== Number(min[1]) ||
      Number(found[2]) < Number(min[2])) {
    throw new Error(repo.name + ' needs a reviewed stable Rust ' + repo.cargo.rust_minimum +
      ' or newer in the same major series. Check inherited toolchain overrides.')
  }
  return output.trim()
}
