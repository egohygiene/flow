// Rehearse pinned Git objects in a disposable bare object store.
// Only --create-candidate creates a local checkout. Never fetch, modify
// source refs or initialize submodules.
import {spawnSync} from 'node:child_process'
import {existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync} from 'node:fs'
import {devNull, tmpdir} from 'node:os'
import {basename, delimiter, dirname, isAbsolute, join, relative, resolve, sep} from 'node:path'
import {parseArgs, TextDecoder} from 'node:util'
import {checkBoundaries, checkCompiler} from './boundaries.mjs'
import {verifyCandidate} from './candidate.mjs'
import {parseListing, project, verifyProjection, verifyTrees, identityOverlay} from './projection.mjs'

const {values:options} = parseArgs({strict:true, allowPositionals:false, options:{
  'create-candidate':{type:'string'},
  'candidate-root':{type:'string'}, 'source-parent':{type:'string'},
  'review-identity':{type:'boolean'}, 'file-map':{type:'boolean'}, 'cargo':{type:'boolean'},
}})
if (!options['source-parent']) throw new Error('--source-parent is required')
const create = options['create-candidate'] !== undefined
if (options['review-identity'] && (!options['candidate-root'] || create || options.cargo)) {
  throw new Error('review the Identity proposal only against an existing mechanical checkout')
}
if (create && (!options['create-candidate'] || options['candidate-root'] !== undefined || options.cargo)) {
  throw new Error('supply one new --create-candidate path and verify Cargo separately')
}
const parent = realpathSync(resolve(options['source-parent']))
const inventory = JSON.parse(readFileSync(new URL('../../docs/work/88/colocation/sources.json', import.meta.url)))
const names = ['flow','renderflow','optiflow','aniflow']
const decoder = new TextDecoder('utf-8', {fatal:true, ignoreBOM:true})
const gitEnv = Object.fromEntries(Object.entries(process.env)
  .filter(([key]) => ['PATH','SystemRoot','TEMP','TMP','HOME','USERPROFILE'].includes(key)))
Object.assign(gitEnv, {GIT_CONFIG_NOSYSTEM:'1', GIT_CONFIG_GLOBAL:devNull,
  GIT_ALLOW_PROTOCOL:'', GIT_NO_LAZY_FETCH:'1', GIT_OPTIONAL_LOCKS:'0',
  GIT_NO_REPLACE_OBJECTS:'1', GIT_TERMINAL_PROMPT:'0', LC_ALL:'C'})

function command(cwd, program, args, env, input) {
  const p = spawnSync(program, args, {cwd, env, input, shell:false,
    timeout:args.includes('bundle') || args.includes('fsck') ? 600000 : 60000, maxBuffer:32 * 1024 * 1024})
  if (p.error) throw p.error
  if (p.status !== 0) throw new Error(program + ' failed in ' + cwd + ' (check pins and complete local clones)')
  return decoder.decode(p.stdout)
}
function git(cwd, ...args) {
  return command(cwd, 'git', ['-c','core.fsmonitor=false',...args], gitEnv)
}
function line(output) {
  if (!/^[^\0\r\n]+\r?\n$/.test(output)) throw new Error('expected one Git value')
  return output.trimEnd()
}
function inside(owner, file) {
  const path = relative(owner, realpathSync(file))
  if (!path || isAbsolute(path) || path === '..' || path.startsWith('..' + sep)) {
    throw new Error('path leaves its project root')
  }
  return path.split(sep).join('/')
}

const sources = {}
const roots = {}
const objects = []
const revisions = {}
for (const name of names) {
  const repo = inventory.repositories.find(r => r.name === name)
  if (!repo || !/^[a-f0-9]{40}$/.test(repo.source_commit)) throw new Error('missing source pin')
  const root = realpathSync(join(parent, name))
  if (inside(parent, root) !== name || realpathSync(line(git(root, 'rev-parse','--show-toplevel'))) !== root) {
    throw new Error('expected independent clone for ' + name)
  }
  const commit = repo.source_commit
  const tree = line(git(root, 'rev-parse','--verify',commit + '^{tree}'))
  const head = line(git(root, 'rev-parse','HEAD'))
  if (tree !== repo.source_tree) throw new Error('tree mismatch for ' + name)
  const store = realpathSync(line(git(root,'rev-parse','--path-format=absolute','--git-path','objects')))
  if (store.includes(delimiter) || store.includes('"')) throw new Error('ambiguous alternate path')
  objects.push(store)
  roots[name] = root
  revisions[name] = {head, pinned:commit, tree, head_matches:head === commit}
  sources[name] = {commit, tree,
    entries:parseListing(git(root, 'ls-tree','--full-tree','-r','-l','-z',commit))}
}
const mapping = project(inventory, sources)

function contains(root, path) {
  const rel = relative(root, path)
  return !isAbsolute(rel) && rel !== '..' && !rel.startsWith('..' + sep)
}

function candidateLocation(path) {
  if (!path) throw new Error('supply a candidate checkout path')
  const root = realpathSync(resolve(path))
  if (Object.values(roots).some(src => contains(src, root) || contains(root, src)) ||
      realpathSync(line(git(root,'rev-parse','--show-toplevel'))) !== root ||
      realpathSync(line(git(root,'rev-parse','--absolute-git-dir'))) !== join(root,'.git')) {
    throw new Error('expected a separate candidate clone outside the sources')
  }
  if (existsSync(join(root,'.git','objects','info','alternates')) ||
      existsSync(join(root,'projects','optiflow','identity','.git'))) {
    throw new Error('use a self-contained candidate without initialized submodules')
  }
  return root
}

function newDestination(path) {
  const target = resolve(path)
  const parent = realpathSync(dirname(target))
  const root = join(parent,basename(target))
  if (existsSync(root)) throw new Error('candidate destination must not exist')
  for (let dir = parent; ; dir = dirname(dir)) {
    if (existsSync(join(dir,'.git')) ||
        (existsSync(join(dir,'HEAD')) && existsSync(join(dir,'objects')))) {
      throw new Error('create a candidate outside all Git repositories')
    }
    if (dir === dirname(dir)) break
  }
  for (const source of Object.values(roots)) {
    if (contains(source, root) || line(git(source,'rev-parse','--is-shallow-repository')) !== 'false') {
      throw new Error('creation requires four separate full source clones')
    }
  }
  return root
}

// Write a four-parent commit only in scratch, then export the reachable
// history through a local bundle. No alternates or remotes in the result.
function createCandidate(scratch, env, tree, root) {
  const identity = {GIT_AUTHOR_NAME:'Flow layout rehearsal', GIT_COMMITTER_NAME:'Flow layout rehearsal',
    GIT_AUTHOR_EMAIL:'rehearsal@example.invalid', GIT_COMMITTER_EMAIL:'rehearsal@example.invalid'}
  const write = (...args) => command(scratch,'git',args,{...env,...identity})
  const branch = 'migration/rehearsal'
  const ref = 'refs/heads/' + branch
  const empty = '0'.repeat(40)
  const bundle = join(scratch,'candidate.bundle')
  const parents = names.flatMap(name => ['-p',sources[name].commit])
  const head = line(write('commit-tree',tree,...parents,'-m','Local Flow mechanical import rehearsal [skip ci]'))
  if (!/^[a-f0-9]{40}$/.test(head)) throw new Error('unexpected candidate ID')
  write('update-ref',ref,head,empty)
  write('bundle','create',bundle,ref)

  // Exclusive creation, no recursive mkdir and no cleanup of caller paths.
  mkdirSync(root,{mode:0o700})
  const local = (...args) => git(root,...args)
  local('init','--quiet','--template=','--object-format=sha1','--initial-branch=' + branch,'.')
  if (candidateLocation(root) !== root || line(local('symbolic-ref','HEAD')) !== ref) {
    throw new Error('unexpected candidate repository')
  }
  local('bundle','verify',bundle)
  local('bundle','unbundle',bundle)
  if (line(local('rev-parse','--verify',head + '^{tree}')) !== tree) throw new Error('restore mismatch')
  local('update-ref',ref,head,empty)
  local('read-tree',head)
  local('checkout-index','--all')
  if (local('remote') !== '') throw new Error('unexpected candidate remote')
  return head
}

function rehearse() {
  const temp = realpathSync(tmpdir())
  for (const root of [...Object.values(roots), ...(candidateRoot ? [candidateRoot] : [])]) {
    if (contains(root, temp)) {
      throw new Error('temporary directory must be outside the source clones')
    }
  }
  const scratch = mkdtempSync(join(temp, 'flow-layout-'))
  try {
    git(scratch, 'init','--bare','--template=','--object-format=sha1','--quiet','.')
    const env = {...gitEnv, GIT_ALTERNATE_OBJECT_DIRECTORIES:objects.join(delimiter)}
    const tree = data => line(command(scratch,'git',['mktree','-z'],env,data))
    const branch = names.slice(1).map(name => '040000 tree ' + sources[name].tree + '\t' + name + '\0')
    const children = tree(branch.join(''))
    const original = git(roots.flow, 'ls-tree','-z',sources.flow.tree)
    const candidate = tree(original + '040000 tree ' + children + '\tprojects\0')
    verifyTrees(inventory.projection,children,candidate)
    const listing = command(scratch,'git',['ls-tree','--full-tree','-r','-l','-z',candidate],env)
    const parity = verifyProjection(mapping, parseListing(listing))
    let identity_proposal
    if (options['review-identity']) {
      const read = path => git(roots.optiflow,'cat-file','blob',sources.optiflow.commit + ':' + path)
      const lock = JSON.parse(read('.config/identity/consumer-lock.json'))
      const file = decoder.decode(readFileSync(new URL('../../docs/work/88/colocation/identity.gitmodules',import.meta.url)))
      const blob = line(command(scratch,'git',['hash-object','-w','--stdin'],env,file))
      const base = command(scratch,'git',['ls-tree','-z',candidate],env)
      const overlay = tree(base + '100644 blob ' + blob + '\t.gitmodules\0')
      const addition = identityOverlay(inventory,lock,read('.gitmodules'),file,blob,overlay)
      const proposed = command(scratch,'git',['ls-tree','--full-tree','-r','-l','-z',overlay],env)
      const checked = verifyProjection([...mapping,addition],parseListing(proposed))
      identity_proposal = {tree:overlay,registration_blob:blob,pin:lock.revision,applied:false,...checked}
    }
    if (create) createdHead = createCandidate(scratch,env,candidate,candidateRoot)
    return {temporary_tree:candidate, identity_proposal, ...parity}
  } finally {
    rmSync(scratch, {recursive:true, force:true})
  }
}

// Explicitly opt in only for trusted clones. Cargo reads the caller's local
// configuration. Compare every owner manifest and lock before requesting metadata.
function inspectCargo(candidate) {
  const packages = []
  const versions = {}
  const compilers = {}
  for (const name of names) {
    const repo = inventory.repositories.find(r => r.name === name)
    const root = candidate ? realpathSync(join(candidate, repo.destination)) : roots[name]
    if (candidate && name !== 'flow' && inside(candidate,root) !== repo.destination) {
      throw new Error('candidate component moved outside its assigned path')
    }
    const validateFiles = () => {
      for (const path of [...repo.cargo.manifests.map(m => m.path), ...repo.cargo.locks]) {
        const file = join(root, path)
        const pinned = sources[name].entries.find(e => e.path === path && e.type === 'blob')
        if (!pinned || inside(root, file) !== path ||
            decoder.decode(readFileSync(file)) !== git(root,'cat-file','blob',pinned.sha)) {
          throw new Error('manifest or lock drift in ' + name)
        }
      }
    }
    validateFiles()
    const env = {...process.env, CARGO_NET_OFFLINE:'true', RUSTUP_AUTO_INSTALL:'0'}
    if (name === 'renderflow' && env.FLOW_RENDERFLOW_TOOLCHAIN) {
      env.RUSTUP_TOOLCHAIN = env.FLOW_RENDERFLOW_TOOLCHAIN
    }
    const cargo = (cwd,args) => command(cwd,'cargo',args,env)
    for (const lock of repo.cargo.locks) {
      const cwd = dirname(join(root,lock))
      compilers[name + '/' + lock] = checkCompiler(repo, command(cwd,'rustc',['--version'],env))
      if (cwd === root) versions[name] = cargo(root,['--version']).trim()
      const metadata = JSON.parse(cargo(cwd,
        ['metadata','--format-version','1','--frozen','--no-deps','--manifest-path',join(cwd,'Cargo.toml')]))
      if (metadata.version !== 1 || realpathSync(metadata.workspace_root) !== cwd) {
        throw new Error('unexpected Cargo workspace root')
      }
      for (const pkg of metadata.packages) {
        packages.push({owner:name, name:pkg.name, version:pkg.version,
          manifest:inside(root,pkg.manifest_path),
          dependencies:pkg.dependencies.map(d => ({name:d.name, source:d.source,
            path:d.path == null ? null : inside(root, join(d.path,'Cargo.toml'))}))})
      }
    }
    validateFiles()
  }
  return {versions, compilers, ...checkBoundaries(inventory,packages)}
}

let createdHead
const candidateRoot = create ? newDestination(options['create-candidate']) :
  options['candidate-root'] === undefined ? null : candidateLocation(options['candidate-root'])
const parity = rehearse()
function verify(priorHead) {
  return verifyCandidate({git:(...args) => git(candidateRoot,...args), mapping, priorHead,
    expectedTree:parity.temporary_tree, parents:names.map(name => sources[name].commit)})
}
let candidate
if (candidateRoot) {
  candidate = verify(createdHead)
  git(candidateRoot,'fsck','--connectivity-only','--no-dangling','--no-reflogs',candidate.head)
}
const cargo = options.cargo ? inspectCargo(candidateRoot) : null
if (candidateRoot) candidate = verify(candidate.head)
const report = {
  schema_version:candidate ? 'flow.layout-rehearsal/v2' : 'flow.layout-rehearsal/v1',
  revisions, parity, candidate, cargo,
  host:{platform:process.platform, arch:process.arch, node:process.version,
    git:line(git(roots.flow,'--version'))},
  head_drift:names.filter(name => !revisions[name].head_matches),
  files:options['file-map'] ? mapping : undefined,
  checks_omitted:[...(options.cargo ? [] : ['Cargo metadata']), 'upstream working tree review',
    'builds', 'submodule registration', 'media processing', 'release and hosting qualification'],
  commits_created:create ? 1 : 0, source_imported:create, transfer_authorized:false,
  local_rehearsal_only:candidate ? true : undefined,
}
console.log(JSON.stringify(report,null,2))
