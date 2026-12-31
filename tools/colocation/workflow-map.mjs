// Human-reviewed disposition of every workflow at the selected pins.
// These are review categories, never runnable commands or permission grants.
const routing = {
  flow:{'ci':'root_checks','workflow-lint':'root_lint'},
  renderflow:{
    benchmarks:'scheduled_review','canonical-planner-fix':'historical_branch_writer',
    ci:'project_checks',commitlint:'suite_commit_policy',conformance:'scheduled_review',
    docs:'pages_review',release:'manual_release','workflow-lint':'project_lint',
  },
  optiflow:{
    adversarial:'scheduled_review',ci:'project_checks',docs:'project_checks',
    identity:'asset_review',pages:'pages_review',release:'manual_release',
    security:'scheduled_review','workflow-lint':'project_lint',
  },
  aniflow:{
    ci:'project_checks',corpus:'scheduled_review','release-candidate':'manual_release',
    'release-check':'project_checks',release:'manual_release','workflow-lint':'project_lint',
  },
}

export function workflowMap(inventory, reports) {
  const owners = Object.keys(routing)
  const rows = []
  if (inventory.repositories.length !== owners.length || reports.length !== owners.length) {
    throw new Error('expected four independent workflow inventories')
  }
  for (const name of owners) {
    const repo = inventory.repositories.find(r => r.name === name)
    const root = name === 'flow' ? '.' : 'projects/' + name
    const plan = reports.find(r => r.name === name)?.plan
    const files = Object.keys(routing[name]).map(key => key + '.yml')
    if (repo?.destination !== root || repo.workflow_files.length !== files.length ||
        files.some(f => !repo.workflow_files.includes('.github/workflows/' + f))) {
      throw new Error('unreviewed workflow inventory in ' + name)
    }
    if (plan?.schema_version !== 'egohygiene.ci-budget-plan/v1' ||
        plan.validation_scope !== 'workflow_sources_only' || plan.event !== 'pull_request' ||
        plan.hosted_opt_in !== false || plan.scheduled_opt_in !== false ||
        plan.product_qualified !== false || plan.domain_evidence !== false ||
        plan.hosted_jobs_executed !== false || plan.qualification_state !== 'qualification_deferred' ||
        !Array.isArray(plan.jobs) || !Array.isArray(plan.manual_authority_exclusions)) {
      throw new Error('expected a source-only budget check for ' + name)
    }
    const excluded = new Set(plan.manual_authority_exclusions)
    const jobs = new Set()
    if (excluded.size !== plan.manual_authority_exclusions.length ||
        [...excluded].some(f => !files.includes(f))) throw new Error('unexpected release exclusion')
    for (const j of plan.jobs) {
      const key = j.workflow + '/' + j.job_id
      const cheap = j.workflow === 'workflow-lint.yml'
      if (!files.includes(j.workflow) || excluded.has(j.workflow) || jobs.has(key) ||
          !/^[A-Za-z0-9_-]+$/.test(j.job_id) || j.cheap !== cheap || j.budget_eligible !== cheap ||
          j.original_conditions_evaluated !== false ||
          j.state !== (cheap ? 'source_check_only' : 'qualification_deferred')) {
        throw new Error('invalid workflow budget row for ' + name)
      }
      jobs.add(key)
    }
    for (const [key, review] of Object.entries(routing[name])) {
      const file = key + '.yml'
      const manual = review === 'manual_release'
      const ids = plan.jobs.filter(j => j.workflow === file).map(j => j.job_id)
      if (manual !== excluded.has(file) || !manual && !ids.length ||
          (key === 'workflow-lint' && (ids.length !== 1 || ids[0] !== 'workflow-expressions'))) {
        throw new Error('missing or misclassified workflow for ' + name)
      }
      rows.push({owner:name, path:(root === '.' ? '' : root + '/') + '.github/workflows/' + file,
        discovery:root === '.' ? 'root' : 'nested_inactive',review,budget_job_ids:ids})
    }
  }
  return {schema_version:'flow.workflow-placement/v1',workflows:rows,
    hosted_jobs_executed:false,workflows_activated:false,release_qualified:false}
}
