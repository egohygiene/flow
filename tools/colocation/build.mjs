// Explicit opt-in. Only run against trusted source, Cargo settings and tools.
import {spawnSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {createReadStream, lstatSync, mkdtempSync, readFileSync, realpathSync, rmSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join, resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
import {parseArgs} from 'node:util'
import {buildArgs, checkHelp, components, inspectLayout} from './standalone.mjs'

const {values, tokens} = parseArgs({strict:true, allowPositionals:false, tokens:true, options:{
  'candidate-root':{type:'string'}, 'source-parent':{type:'string'},
}})
if (!values['candidate-root'] || !values['source-parent'] || tokens.length !== 2) {
  throw new Error('supply --source-parent and --candidate-root once each')
}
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
  const bin = join(target,'debug',name + (process.platform === 'win32' ? '.exe' : ''))
  const digest = await sha256(bin)
  const help = run(name + ' help',cwd,bin,['--help'],local,30000)
  checkHelp(name,help)
  if (await sha256(bin) !== digest) throw new Error('binary changed during help invocation')
  return {name,root,package:component.package,sha256:digest,help_verified:true}
}

const initial = verify()
const temp = mkdtempSync(join(realpathSync(tmpdir()),'flow-standalone-'))
try {
  const tools = []
  for (const component of components) tools.push(await build(temp,component))
  verify(initial)
  console.log(JSON.stringify({schema_version:'flow.standalone-rehearsal/v1',
    candidate:initial.candidate, revisions:initial.revisions, host:initial.host,
    head_drift:initial.head_drift, cargo:initial.cargo, tools,
    inputs_rechecked:true, installed:false, release_qualified:false, transfer_authorized:false},null,2))
} finally {
  rmSync(temp,{recursive:true,force:true})
}
