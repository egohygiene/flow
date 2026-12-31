// Execute only the trusted control checkout's budget reader against each
// verified project. Do not copy workflows or dispatch Actions.
import {spawnSync} from 'node:child_process'
import {readFileSync, realpathSync} from 'node:fs'
import {join, resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
import {parseArgs} from 'node:util'
import {components} from './standalone.mjs'
import {workflowMap} from './workflow-map.mjs'

const {values,tokens} = parseArgs({tokens:true,strict:true,allowPositionals:false,options:{
  'source-parent':{type:'string'}, 'candidate-root':{type:'string'},
}})
if (tokens.length !== 2 || !values['source-parent'] || !values['candidate-root']) {
  throw new Error('supply both source and candidate locations')
}
const sources = realpathSync(resolve(values['source-parent']))
const candidate = realpathSync(resolve(values['candidate-root']))
const inventory = JSON.parse(readFileSync(new URL('../../docs/work/88/colocation/sources.json',import.meta.url)))
const budget = fileURLToPath(new URL('../../scripts/ci_budget.py',import.meta.url))
const verifier = fileURLToPath(new URL('./rehearse.mjs',import.meta.url))
function run(program, args, timeout) {
  const p = spawnSync(program,args,{encoding:'utf8',shell:false,timeout,maxBuffer:2 * 1024 * 1024,
    stdio:['ignore','pipe','inherit']})
  if (p.error) throw p.error
  if (p.status !== 0) throw new Error('local source check failed')
  return JSON.parse(p.stdout)
}
const verify = () => run(process.execPath,[verifier,'--source-parent',sources,'--candidate-root',candidate],900000)
const first = verify()
if (first.candidate?.tree !== inventory.projection.root_tree) throw new Error('expected pinned candidate')
const plans = components.map(({name,root}) => ({name,plan:run('python3',
  ['-I','-B',budget,'--root',join(candidate,root),'--event','pull_request',
    '--hosted-enabled','false','--scheduled-enabled','false'],30000)}))
const evidence = workflowMap(inventory,plans)
if (JSON.stringify(verify()) !== JSON.stringify(first)) throw new Error('layout changed during workflow review')
console.log(JSON.stringify({...evidence,candidate:first.candidate,head_drift:first.head_drift,
  retention_review:plans.map(({name,plan}) => ({name,items:plan.retention_review}))},null,2))
