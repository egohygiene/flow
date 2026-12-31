import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {workflowMap} from './workflow-map.mjs'

const inventory = JSON.parse(readFileSync(new URL('../../docs/work/88/colocation/sources.json',import.meta.url)))
const reports = inventory.repositories.map(({name,workflow_files}) => {
  const files = workflow_files.map(p => p.split('/').at(-1))
  const manual = files.filter(f => ['release.yml','release-candidate.yml'].includes(f))
  const jobs = files.filter(f => !manual.includes(f)).map(workflow => {
    const cheap = workflow === 'workflow-lint.yml'
    return {workflow,job_id:cheap ? 'workflow-expressions' : 'test',cheap,budget_eligible:cheap,
      original_conditions_evaluated:false,state:cheap ? 'source_check_only' : 'qualification_deferred'}
  })
  return {name,plan:{schema_version:'egohygiene.ci-budget-plan/v1',validation_scope:'workflow_sources_only',
    event:'pull_request',hosted_opt_in:false,scheduled_opt_in:false,product_qualified:false,domain_evidence:false,
    hosted_jobs_executed:false,qualification_state:'qualification_deferred',jobs,manual_authority_exclusions:manual}}
})
const result = workflowMap(inventory,reports)
const count = review => result.workflows.filter(w => w.review === review).length
assert.equal(result.workflows.length,24)
assert.equal(result.workflows.filter(w => w.discovery === 'nested_inactive').length,22)
assert.equal(count('manual_release'),4)
assert.equal(count('historical_branch_writer'),1)
assert.equal(count('pages_review'),2)
assert.equal(count('scheduled_review'),5)
assert.equal(result.workflows_activated,false)
for (const mutate of [
  x => x[0].plan.hosted_opt_in = true,
  x => x[1].plan.jobs[0].budget_eligible = true,
  x => x[2].plan.jobs.pop(),
  x => x[3].plan.manual_authority_exclusions.pop(),
  x => x[3].plan.jobs.push(x[3].plan.jobs[0]),
  x => x[0].plan.jobs[0].workflow = 'unexpected.yml',
  x => x[0].plan.manual_authority_exclusions.push('ci.yml'),
  x => x[1].plan.product_qualified = true,
  x => x.pop(),
]) {
  const test = structuredClone(reports)
  mutate(test)
  assert.throws(() => workflowMap(inventory,test),/budget|workflow/)
}
const changed = structuredClone(inventory)
changed.repositories[0].workflow_files.push('.github/workflows/unreviewed.yml')
assert.throws(() => workflowMap(changed,reports),/unreviewed/)
