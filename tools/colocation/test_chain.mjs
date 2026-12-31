import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {checkRestore, checkCheckout} from './chain.mjs'

const inventory = JSON.parse(readFileSync(new URL('../../docs/work/88/colocation/sources.json',import.meta.url)))
const sources = ['flow','renderflow','optiflow','aniflow'].map(name =>
  inventory.repositories.find(r => r.name === name))
const asset = sources[2].gitlinks[0]
const row = r => ({name:r.name,pinned:r.source_commit,pinned_tree:r.source_tree,main:r.source_commit,
  local_restore_verified:true,bundle_sha256:'b'.repeat(64),bundle_bytes:'128',
  ...r.recovery,...(r.name === 'identity' ? {refs_sha256:'d'.repeat(64)} :
    {pinned_checkout:r.source_commit,snapshot_matches:true,ref_review_required:false})})
const restore = {schema_version:'flow.local-restore/v1',reports:sources.map(row),
  identity_backup:row({...asset,name:'identity'}),snapshot_matches:true,retained_pinned_sources:true,
  gitlink_contents_verified:true,submodules_initialized:false,cleanup_authorized:false,cutover_authorized:false}
const capture = {schema_version:'flow.public-git-capture/v1',cutover_authorized:false,
  observations:[...restore.reports,restore.identity_backup].map(r => ({
    name:r.name,main:r.main,refs_sha256:r.refs_sha256,heads_and_tags:r.name === 'identity' ? 1 :
      r.branch_count + r.tag_count}))}
assert.deepEqual(checkRestore(inventory,capture,restore,0),{drift:[],captured_bundle_bytes_verified:false})
const exact = structuredClone(capture)
exact.schema_version = 'flow.public-git-capture/v2'
for (const [i,row] of [...restore.reports,restore.identity_backup].entries()) {
  Object.assign(exact.observations[i],{bundle_bytes:row.bundle_bytes,bundle_sha256:row.bundle_sha256})
}
assert.deepEqual(checkRestore(inventory,exact,restore,0),{drift:[],captured_bundle_bytes_verified:true})
for (const change of [
  x => x.observations[0].bundle_sha256 = '1'.repeat(64),
  x => x.observations[1].bundle_bytes = '127',
  x => delete x.observations[2].bundle_sha256,
  x => x.observations[3].bundle_bytes = 128,
  x => delete x.observations[4].bundle_bytes,
  x => x.observations[4].bundle_sha256 = '0'.repeat(64),
  x => x.schema_version = 'flow.public-git-capture/v1',
  x => x.schema_version = 'flow.public-git-capture/v3',
]) {
  const altered = structuredClone(exact)
  change(altered)
  assert.throws(() => checkRestore(inventory,altered,restore,0),/bundle differs|incomplete/)
}
assert.throws(() => checkRestore(inventory,capture,restore,3),/status/)
const updated = structuredClone({restore,capture})
const moved = {refs_sha256:'f'.repeat(64),main:'e'.repeat(40)}
Object.assign(updated.restore.reports[0],moved,{snapshot_matches:false,ref_review_required:true})
Object.assign(updated.capture.observations[0],moved)
updated.restore.snapshot_matches = false
assert.deepEqual(checkRestore(inventory,updated.capture,updated.restore,3),
  {drift:['flow'],captured_bundle_bytes_verified:false})
assert.throws(() => checkRestore(inventory,capture,updated.restore,3),/differs/)
for (const change of [
  x => x.identity_backup.pinned = '0'.repeat(40),
  x => x.identity_backup.pinned_checkout = asset.source_commit,
  x => x.reports[2].pinned_checkout = asset.source_commit,
  x => x.reports[0].local_restore_verified = false,
  x => x.reports[1].ref_review_required = true,
  x => x.reports[2].bundle_sha256 = '',
  x => x.cleanup_authorized = true,
  x => x.submodules_initialized = true,
  x => x.reports.reverse(),
]) {
  const test = structuredClone(restore)
  change(test)
  assert.throws(() => checkRestore(inventory,capture,test,0),/differs|inconsistent|incomplete/)
}

const tree = inventory.projection.root_tree
const imported = {schema_version:'flow.layout-rehearsal/v2',local_rehearsal_only:true,transfer_authorized:false,
  commits_created:1,source_imported:true,head_drift:[],parity:{temporary_tree:tree},
  candidate:{tree,head:'a'.repeat(40),adoption_authorized:false,parents:sources.map(r => r.source_commit),
    parity:{verified_entries:sources.reduce((n,r) => n + r.counts.entries,0),
      submodules_initialized:false,gitlinks:['projects/optiflow/identity']}}}
checkCheckout(inventory,imported)
const clone = {...imported,commits_created:0,source_imported:false}
checkCheckout(inventory,clone,imported)
for (const change of [
  x => x.candidate.head = 'e'.repeat(40),
  x => x.candidate.parents.reverse(),
  x => x.candidate.parity.verified_entries--,
  x => x.candidate.parity.gitlinks = [],
  x => x.candidate.tree = inventory.projection.projects_tree,
  x => x.head_drift.push('aniflow'),
  x => x.source_imported = true,
  x => x.transfer_authorized = true,
]) {
  const test = structuredClone(clone)
  change(test)
  assert.throws(() => checkCheckout(inventory,test,imported),/differs/)
}
