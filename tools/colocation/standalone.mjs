// Explicit owner roots and targets. No executable lookup by provider output.
export const components = [
  {name:'flow', root:'.', package:'flow'},
  {name:'renderflow', root:'projects/renderflow', package:'renderflow-cli'},
  {name:'optiflow', root:'projects/optiflow', package:'optiflow'},
  {name:'aniflow', root:'projects/aniflow', package:'aniflow'},
]

export function buildArgs(component, target) {
  return ['build','--frozen','--package',component.package,'--bin',component.name,'--target-dir',target]
}

export function inspectLayout(report, inventory, previous) {
  const {candidate, cargo} = report
  if (report.schema_version !== 'flow.layout-rehearsal/v2' ||
      report.local_rehearsal_only !== true || report.transfer_authorized !== false ||
      report.commits_created !== 0 || candidate?.adoption_authorized !== false ||
      !/^[a-f0-9]{40}$/.test(candidate.head) || candidate.tree !== report.parity?.temporary_tree ||
      !/^[a-f0-9]{40}$/.test(candidate.tree) || candidate.parents?.length !== components.length ||
      cargo?.packages?.length !== 8 || cargo.owner_paths?.length !== 4) {
    throw new Error('require a verified mechanical checkout with frozen Cargo metadata')
  }
  const packages = []
  let entries = 0
  for (const [i, component] of components.entries()) {
    const repo = inventory.repositories.find(r => r.name === component.name)
    if (!repo || repo.destination !== component.root || repo.source_commit !== candidate.parents[i] ||
        !cargo.versions[component.name] || repo.cargo.locks.some(lock =>
          !cargo.compilers[component.name + '/' + lock])) throw new Error('owner or toolchain mismatch')
    packages.push(...repo.cargo.manifests.map(m => m.package).filter(Boolean))
    entries += repo.counts.entries
  }
  if (candidate.parity?.verified_entries !== entries ||
      JSON.stringify(packages.sort()) !== JSON.stringify(cargo.packages)) {
    throw new Error('incomplete source or package check')
  }
  if (previous && JSON.stringify(previous) !== JSON.stringify(report)) {
    throw new Error('checkout, source tips or toolchain changed during run')
  }
}

export function checkHelp(name, output) {
  const format = name === 'flow' ? /flow COMMAND\r?\nCommands:/ : /usage:|--help/i
  if (!new RegExp('\\b' + name + '\\b', 'i').test(output) || !format.test(output)) {
    throw new Error('unexpected help for ' + name)
  }
}
