// Run the real Task v3 entry point. The stub only records argv, so no
// private inputs, installations or external services are needed.
import assert from 'node:assert/strict'
import {spawnSync} from 'node:child_process'
import {mkdtempSync, realpathSync, rmSync, writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {fileURLToPath} from 'node:url'

const cwd = fileURLToPath(new URL('../',import.meta.url))
const root = mkdtempSync(join(realpathSync(tmpdir()),'flow preview µ '))
const stub = join(root,'record arguments')
const pin = 'a'.repeat(64)
const old = 'b'.repeat(64)
const env = {HOME:root,PATH:process.env.PATH}
const run = (vars,expected) => {
  const args = ['--silent','suite:preview','FLOW_BIN=' + stub,...Object.entries(vars).map(([k,v]) => k + '=' + v)]
  const p = spawnSync('task',args,{cwd,env,shell:false,encoding:'utf8',timeout:15000})
  if (p.error) throw p.error
  if (expected === null) {
    assert.notEqual(p.status,0)
    assert.equal(p.stdout,'')
  } else {
    assert.equal(p.status,0,p.stderr)
    assert.deepEqual(p.stdout.split('\0'),['studio',...expected,'--format','json',''])
  }
}
try {
  writeFileSync(stub,"#!/bin/sh\nprintf '%s\\000' \"$@\"\n",{flag:'wx',mode:0o700})
  const dir = {STUDIO_DIR:root,STUDIO_REFRESH_SHA256:pin}
  const files = {STUDIO_PRESET:join(root,'studio.json'),STUDIO_WORK:join(root,'work.json'),
    STUDIO_REFRESH:join(root,'refresh.json'),STUDIO_REFRESH_SHA256:pin}
  const base = ['--preset',files.STUDIO_PRESET,'--work',files.STUDIO_WORK,
    '--refresh',files.STUDIO_REFRESH,'--expect-refresh-sha256',pin]
  run(dir,base)
  run(files,base)
  const other = join(root,'project & variants.json')
  const prior = join(root,'previous result.json')
  const changed = [...base]
  changed[3] = other
  run({...dir,STUDIO_WORK:other,STUDIO_PROFILE:'storage',STUDIO_TARGETS:'listening,stream',
    STUDIO_PREVIOUS:prior,STUDIO_PREVIOUS_SHA256:old},[...changed,'--profile','storage',
    '--targets','listening,stream','--previous-refresh',prior,'--expect-previous-sha256',old])
  run({...dir,STUDIO_TARGETS:'stream'},[...base,'--targets','stream'])
  run({...dir,STUDIO_PROFILE:'full'},[...base,'--profile','full'])
  run({...dir,STUDIO_PREVIOUS:prior},null)
  run({...dir,STUDIO_PREVIOUS_SHA256:old},null)
  run({STUDIO_REFRESH_SHA256:pin},null)
  run({STUDIO_DIR:root},null)
} finally {
  rmSync(root,{recursive:true,force:true})
}
