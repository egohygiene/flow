// Explicit opt-in. Only run against trusted source, Cargo settings and tools.
import {spawnSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {createReadStream, lstatSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join, resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
import {parseArgs} from 'node:util'
import {buildArgs, checkHelp, components, inspectLayout} from './standalone.mjs'
import {checkStudio} from './studio.mjs'
import {checkFixture} from '../studio_refresh_fixture.mjs'
import {checkRehearsal, document, selectedControl} from '../hevc_contract.mjs'

const {values, tokens} = parseArgs({strict:true, allowPositionals:false, tokens:true, options:{
  'candidate-root':{type:'string'}, 'source-parent':{type:'string'},
  'studio-refresh':{type:'boolean'}, 'export-synthetic-only':{type:'boolean'}, preset:{type:'string'}, 'tools-directory':{type:'string'},
  crf:{type:'string'}, quality:{type:'string'},
}})
const exporting = values['export-synthetic-only'] === true
const studio = values['studio-refresh'] === true
if (!values['candidate-root'] || !values['source-parent'] || tokens.length !== Object.keys(values).length ||
    (exporting ? studio || !values.preset || !values['tools-directory'] : tokens.length !== (studio ? 3 : 2))) {
  throw new Error('supply both roots once and select only one rehearsal mode')
}
const control = exporting ? selectedControl(values.preset,values) : {}
const directory = exporting ? realpathSync(resolve(values['tools-directory'])) : undefined
const candidate = realpathSync(resolve(values['candidate-root']))
const parent = realpathSync(resolve(values['source-parent']))
const inventory = JSON.parse(readFileSync(new URL('../../docs/work/88/colocation/sources.json', import.meta.url)))
const verifier = fileURLToPath(new URL('./rehearse.mjs', import.meta.url))
const env = {...process.env, CARGO_NET_OFFLINE:'true', RUSTUP_AUTO_INSTALL:'0', NO_COLOR:'1'}

function run(label, cwd, program, args, environment, timeout) {
  const p = spawnSync(program,args,{cwd,env:environment,shell:false,encoding:'utf8',timeout,
    maxBuffer:8 * 1024 * 1024,stdio:['ignore','pipe','inherit']})
  if (p.error) throw p.error
  if (p.status !== 0) throw new Error(label + ' failed')
  return p.stdout
}
function verify(previous) {
  const report = JSON.parse(run('layout check',candidate,process.execPath,
    [verifier,'--source-parent',parent,'--candidate-root',candidate,'--cargo'],env,900000))
  inspectLayout(report,inventory,previous)
  return report
}
async function sha256(path) {
  const file = lstatSync(path)
  if (!file.isFile() || file.size < 1 || file.size > 2 ** 31 || realpathSync(path) !== path) {
    throw new Error('expected an ordinary local executable')
  }
  const hash = createHash('sha256')
  for await (const chunk of createReadStream(path)) hash.update(chunk)
  return hash.digest('hex')
}

function executable(temp, name) {
  return join(temp,name,'debug',name + (process.platform === 'win32' ? '.exe' : ''))
}

async function build(temp, component) {
  const {name, root} = component
  const cwd = join(candidate,root)
  const target = join(temp,name)
  const local = {...env}
  if (name === 'renderflow' && env.FLOW_RENDERFLOW_TOOLCHAIN) {
    local.RUSTUP_TOOLCHAIN = env.FLOW_RENDERFLOW_TOOLCHAIN
  }
  console.error('Checking ' + name)
  run(name + ' build',cwd,'cargo',buildArgs(component,target),local,1800000)
  const bin = executable(temp,name)
  const digest = await sha256(bin)
  const help = run(name + ' help',cwd,bin,['--help'],local,30000)
  checkHelp(name,help)
  if (await sha256(bin) !== digest) throw new Error('binary changed during help invocation')
  return {name,root,package:component.package,sha256:digest,help_verified:true}
}

async function measure(temp, tools) {
  const bench = join(candidate,'projects','optiflow','scripts','optiflow-bench.mjs')
  const pins = Object.fromEntries(tools.map(tool => [tool.name,tool.sha256]))
  pins['optiflow-bench'] = await sha256(bench)
  const driver = join(candidate,'tools','rehearse_hevc.mjs')
  const args = [driver,'--export-synthetic-only','--measured','--preset',values.preset,
    '--flow',executable(temp,'flow'),'--renderflow',executable(temp,'renderflow'),
    '--optiflow-bench',bench,'--tools-directory',directory]
  for (const [key,value] of Object.entries(control)) args.push('--' + key,String(value))
  const p = spawnSync(process.execPath,args,{cwd:candidate,env,shell:false,encoding:'utf8',
    timeout:900000,maxBuffer:8 * 1024 * 1024,stdio:['ignore','pipe','inherit']})
  if (p.error) throw p.error
  if (p.status !== 0 && p.status !== 4) throw new Error('synthetic HEVC rehearsal failed')
  return checkRehearsal(document(p.stdout),p.status,values.preset,control,pins)
}

async function refresh(temp, initial, tools) {
  const owner = join(candidate,'projects','renderflow')
  const local = {...env}
  if (env.FLOW_RENDERFLOW_TOOLCHAIN) local.RUSTUP_TOOLCHAIN = env.FLOW_RENDERFLOW_TOOLCHAIN
  const target = join(temp,'renderflow')
  run('Renderflow route example',owner,'cargo',['build','--frozen','--package','renderflow',
    '--example','studio_routes','--target-dir',target],local,1800000)
  const example = join(target,'debug','examples','studio_routes' + (process.platform === 'win32' ? '.exe' : ''))
  const exampleHash = await sha256(example)
  const routes = join(temp,'routes.json')
  const bytes = run('finite route preview',owner,example,[],local,30000)
  document(bytes)
  writeFileSync(routes,bytes,{flag:'wx',mode:0o600})
  const packet = join(candidate,'examples','publishing','refresh.json')
  const driver = join(candidate,'tools','rehearse_studio_refresh.mjs')
  const pins = {head:initial.candidate.head, binary:tools.find(t => t.name === 'flow').sha256,
    fixture:await sha256(packet), routes:await sha256(routes),
    expectations:checkFixture(document(readFileSync(packet,'utf8')))}
  const flow = executable(temp,'flow')
  const output = run('Studio refresh',candidate,process.execPath,[driver,flow,routes],
    {...env,REFRESH_RENDERFLOW:owner,GIT_OPTIONAL_LOCKS:'0',GIT_ALLOW_PROTOCOL:''},900000)
  const evidence = checkStudio(document(output),pins)
  if (await sha256(flow) !== pins.binary || await sha256(example) !== exampleHash ||
      await sha256(packet) !== pins.fixture || await sha256(routes) !== pins.routes) {
    throw new Error('Studio inputs changed during rehearsal')
  }
  return {example_sha256:exampleHash,evidence}
}

const initial = verify()
const temp = mkdtempSync(join(realpathSync(tmpdir()),'flow-standalone-'))
try {
  const tools = []
  for (const component of components) {
    if (!exporting || ['flow','renderflow'].includes(component.name)) tools.push(await build(temp,component))
  }
  const preview = studio ? await refresh(temp,initial,tools) : undefined
  const hevc = exporting ? await measure(temp,tools) : undefined
  verify(initial)
  if (hevc?.status === 'unavailable') process.exitCode = 4
  const schema = exporting ? 'flow.candidate-hevc/v1' :
    studio ? 'flow.candidate-studio/v1' : 'flow.standalone-rehearsal/v1'
  console.log(JSON.stringify({schema_version:schema,hevc,studio:preview,
    candidate:initial.candidate, revisions:initial.revisions, host:initial.host,
    head_drift:initial.head_drift, cargo:initial.cargo, tools,
    inputs_rechecked:true, installed:false, release_qualified:false, transfer_authorized:false},null,2))
} finally {
  rmSync(temp,{recursive:true,force:true})
}
