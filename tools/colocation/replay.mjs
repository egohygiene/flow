// Restore only from a local capture. Do not download, build or run imported code.
import {spawnSync} from 'node:child_process'
import {readFileSync, realpathSync, writeFileSync} from 'node:fs'
import {devNull} from 'node:os'
import {join, resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
import {parseArgs} from 'node:util'
import {checkCheckout, checkRestore} from './chain.mjs'
import {freshDestination} from './storage.mjs'

const {values,tokens} = parseArgs({tokens:true,strict:true,allowPositionals:false,options:{
  'backup-root':{type:'string'}, 'run-root':{type:'string'},
}})
if (tokens.length !== 2 || !values['backup-root'] || !values['run-root']) {
  throw new Error('supply --backup-root and a new --run-root outside it')
}
const backup = realpathSync(resolve(values['backup-root']))
const capture = JSON.parse(readFileSync(join(backup,'capture.json'),'utf8'))
const inventory = JSON.parse(readFileSync(new URL('../../docs/work/88/colocation/sources.json',import.meta.url)))
const root = freshDestination(values['run-root'],[backup])
const sources = join(root,'sources')
const candidate = join(root,'candidate')
const clone = join(root,'clone')
const env = Object.fromEntries(Object.entries(process.env)
  .filter(([key]) => ['PATH','SystemRoot','TEMP','TMP','TMPDIR'].includes(key)))
Object.assign(env,{HOME:root,USERPROFILE:root,GIT_CONFIG_NOSYSTEM:'1',GIT_CONFIG_GLOBAL:devNull,
  GIT_ALLOW_PROTOCOL:'file',GIT_NO_LAZY_FETCH:'1',GIT_NO_REPLACE_OBJECTS:'1',GIT_TERMINAL_PROMPT:'0'})

function record(name, data) {
  writeFileSync(join(root,name + '.json'),JSON.stringify(data,null,2) + '\n',{flag:'wx',mode:0o600})
}
function run(program, args, allowed = [0]) {
  const child = spawnSync(program,args,{cwd:root,env,encoding:'utf8',shell:false,
    stdio:['ignore','pipe','inherit'],maxBuffer:16 * 1024 * 1024,timeout:3600000})
  if (child.error) throw child.error
  if (!allowed.includes(child.status)) throw new Error('failed at ' + args[0])
  return child
}
const script = name => fileURLToPath(new URL('./' + name + '.mjs',import.meta.url))
const layout = args => JSON.parse(run(process.execPath,[script('rehearse'),'--source-parent',sources,...args]).stdout)

console.error('Restoring four pinned checkouts and checking Identity')
const restored = run(process.execPath,[script('restore'),'--mirror-parent',join(backup,'mirrors'),
  '--bundle-parent',join(backup,'bundles'),'--with-identity','--restore-sources',sources],[0,3])
const recovery = JSON.parse(restored.stdout)
const {drift,captured_bundle_bytes_verified} = checkRestore(inventory,capture,recovery,restored.status)
if (!captured_bundle_bytes_verified) {
  console.error('Legacy capture verified by refs only. Original bundle checksums unavailable.')
}
record('restore',recovery)
if (drift.length) console.error('Dated ref changes require review for ' + drift.join(', ') +
  '. Continuing only with the pinned local rehearsal.')

console.error('Comparing and materializing the four pinned trees')
const imported = layout(['--create-candidate',candidate])
checkCheckout(inventory,imported)
record('import',imported)

console.error('Checking a fresh clone with independent object storage')
run('git',['clone','--quiet','--no-local','--no-tags','--no-recurse-submodules','--template=',
  '--single-branch','--branch=migration/rehearsal',candidate,clone])
run('git',['-C',clone,'remote','remove','origin'])
run('git',['-C',clone,'fsck','--full','--no-dangling','--no-reflogs'])
const fresh = layout(['--candidate-root',clone])
checkCheckout(inventory,fresh,imported)
record('clone',fresh)
const report = {schema_version:'flow.local-replay/v1',candidate:fresh.candidate,
  host:fresh.host, snapshot_drift:drift, captured_bundle_bytes_verified, pinned_restores_verified:true,
  identity_backup_verified:true, independent_clone_verified:true, submodules_initialized:false,
  builds_verified:false, release_qualified:false, cutover_authorized:false, cleanup_authorized:false}
record('summary',report)
console.log(JSON.stringify(report,null,2))
