// The sole network step of the rehearsal. Clone only these five public
// GitHub origins, never URLs from a working tree or operator configuration.
import {spawnSync} from 'node:child_process'
import {mkdirSync, writeFileSync} from 'node:fs'
import {devNull} from 'node:os'
import {join} from 'node:path'
import {parseArgs, TextDecoder} from 'node:util'
import {bundleIdentity, bundleStat} from './bundle.mjs'
import {refs, refDigest, sameRefs} from './recovery.mjs'
import {freshDestination} from './storage.mjs'

const {values,tokens} = parseArgs({tokens:true,allowPositionals:false,strict:true,options:{
  'backup-root':{type:'string'}, 'download-public':{type:'boolean'}, 'receipt-only':{type:'boolean'},
}})
if (tokens.length !== Object.keys(values).length || !values['download-public'] || !values['backup-root']) {
  throw new Error('use --download-public and a new --backup-root on private storage')
}
const backup = freshDestination(values['backup-root'])
const mirrors = join(backup,'mirrors')
const bundles = join(backup,'bundles')
for (const dir of [mirrors,bundles]) mkdirSync(dir,{mode:0o700})
const decoder = new TextDecoder('utf-8',{fatal:true,ignoreBOM:true})
const env = Object.fromEntries(Object.entries(process.env)
  .filter(([key]) => ['PATH','SystemRoot','TMP','TEMP'].includes(key)))
Object.assign(env,{GIT_CONFIG_NOSYSTEM:'1', GIT_CONFIG_GLOBAL:devNull, HOME:backup,
  USERPROFILE:backup, GIT_TERMINAL_PROMPT:'0', GIT_NO_REPLACE_OBJECTS:'1',
  GIT_NO_LAZY_FETCH:'1', GIT_OPTIONAL_LOCKS:'0', LC_ALL:'C'})

function git(cwd, args, network = false) {
  const p = spawnSync('git',['-c','http.followRedirects=false','-c','credential.helper=',
    '-c','core.fsmonitor=false',...args],{cwd,shell:false,timeout:1800000,
    env:{...env,GIT_ALLOW_PROTOCOL:network ? 'https' : ''},maxBuffer:16 * 1024 * 1024})
  if (p.error || p.status !== 0) throw new Error('public source capture failed at git ' + args[0])
  return decoder.decode(p.stdout)
}

const observations = []
for (const name of ['flow','renderflow','optiflow','aniflow','identity']) {
  console.error('Preserving ' + name)
  const origin = 'https://github.com/egohygiene/' + name + '.git'
  const remote = () => refs(git(backup,['ls-remote','--refs','--heads','--tags',origin],true)
    .replaceAll('\t',' '))
  const mirror = join(mirrors,name + '.git')
  const bundle = join(bundles,name + '.bundle')
  const before = remote()
  git(backup,['clone','--mirror','--quiet','--template=','--no-local',origin,mirror],true)
  const local = refs(git(mirror,['show-ref','--heads','--tags']))
  sameRefs(before,local)
  git(mirror,['bundle','create',bundle,'--branches','--tags'])
  const initial = bundleStat(bundle)
  sameRefs(local,refs(git(mirror,['bundle','list-heads',bundle])))
  const identity = await bundleIdentity(bundle,initial)
  sameRefs(local,remote())
  observations.push({name,main:local.get('refs/heads/main'),refs_sha256:refDigest(local),
    heads_and_tags:local.size,...identity,observed_at:new Date().toISOString()})
}
const result = JSON.stringify({schema_version:'flow.public-git-capture/v2', observations,
  local_restore_verified:false, hosting_metadata_verified:false, cutover_authorized:false},null,2)
writeFileSync(join(backup,'capture.json'),result + '\n',{flag:'wx',mode:0o600})
// A combined rehearsal reserves stdout for the final replay document.
if (!values['receipt-only']) console.log(result)
