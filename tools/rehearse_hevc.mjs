// Run explicitly selected, trusted local development tools on a fresh Optiflow pack.
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import {parseArgs, TextDecoder} from "node:util";
import {candidate, document, fixture, request, requireCheck, resolvePlan} from "./hevc_contract.mjs";

const MiB = 1024 * 1024;
const decoder = new TextDecoder("utf-8", {fatal:true});

function sha(file, limit) {
  const info = fs.lstatSync(file);
  requireCheck(info.isFile() && info.size > 0 && info.size <= limit &&
    fs.realpathSync(file) === file, "Expected a bounded ordinary file");
  const hash = createHash("sha256");
  const fd = fs.openSync(file, "r"), buffer = Buffer.alloc(MiB);
  let read = 0;
  try {
    while (read < info.size) {
      const n = fs.readSync(fd, buffer, 0, Math.min(buffer.length, info.size - read), null);
      requireCheck(n > 0, "File shortened during read");
      hash.update(buffer.subarray(0, n));
      read += n;
    }
    const end = fs.fstatSync(fd);
    requireCheck(end.size === info.size && end.ino === info.ino && end.dev === info.dev &&
      end.mtimeMs === info.mtimeMs, "File changed during read");
    return hash.digest("hex");
  } finally {
    fs.closeSync(fd);
  }
}

function run(label, program, args, cwd) {
  const env = Object.fromEntries(["HOME","PATH","LANG","LC_ALL","TMPDIR","USER"]
    .filter(k => process.env[k]).map(k => [k, process.env[k]]));
  const result = spawnSync(program, args, {cwd, env, shell:false, timeout:600000,
    maxBuffer:MiB, stdio:["ignore","pipe","pipe"]});
  requireCheck(!result.error && !result.signal && result.status === 0,
    label + " failed (" + (result.error?.code || result.signal || result.status) + "). " +
    decoder.decode(result.stderr ?? new Uint8Array()).slice(0, 500));
  return document(decoder.decode(result.stdout));
}

function absent(file) {
  requireCheck(!fs.lstatSync(file, {throwIfNoEntry:false}), "Planned destination was created");
}

function rehearse(root, programs, route) {
  const pack = path.join(root, "test video 夢");
  const started = run("Optiflow pack", process.execPath,
    [programs["optiflow-bench"], "prepare", "--profile", "quick", "--directory", pack], root);
  const manifestFile = path.join(pack, "manifest.json");
  requireCheck(started.directory === pack && started.manifest === manifestFile &&
    started.native_qualification === false, "Unexpected generation summary");
  const manifestHash = sha(manifestFile, MiB);
  const manifest = document(decoder.decode(fs.readFileSync(manifestFile)));
  const cases = ["inputs/landscape-motion.mp4", "negatives/video-only.mp4"].map(relative => {
    const source = path.join(pack, relative);
    const observed = fixture(manifest, relative, sha(source, 8 * MiB), fs.statSync(source).size);
    return {relative, source, observed};
  });
  const checked = [];
  let selected;
  for (const [i, {relative, source, observed}] of cases.entries()) {
    const output = path.join(root, "planned " + i + ".mp4");
    const file = path.join(root, "query " + i + ".json");
    const query = request(route, source, output);
    fs.writeFileSync(file, JSON.stringify(query), {flag:"wx", mode:0o600});
    absent(output);
    const plan = run("Flow plan", programs.flow, ["ffmpeg-plan","--request",file,"--format","json"], root);
    selected = resolvePlan(plan, query);
    absent(output);
    requireCheck(sha(source, 8 * MiB) === observed.source_sha256, "Source changed during planning");
    const report = run("Renderflow " + route, programs["check-hevc"], [source, JSON.stringify(selected)], root);
    checked.push({fixture:relative, ...candidate(report, selected, observed)});
  }
  for (const [i, item] of cases.entries()) {
    absent(path.join(root, "planned " + i + ".mp4"));
    requireCheck(sha(item.source, 8 * MiB) === item.observed.source_sha256, "Source changed during check");
  }
  requireCheck(sha(manifestFile, MiB) === manifestHash, "Pack manifest changed");
  requireCheck(checked[0].ffmpeg === checked[1].ffmpeg && checked[0].ffprobe === checked[1].ffprobe,
    "Encoder or probe version changed between cases");
  return {schema_version:"flow.hevc-rehearsal/v1", preset:selected, cases:checked,
    manifest_sha256:manifestHash, inputs_unchanged:true, published:false, release_qualified:false};
}

function main() {
  const names = ["flow","check-hevc","optiflow-bench"];
  const options = Object.fromEntries([...names, "preset"].map(name => [name, {type:"string"}]));
  const {values, tokens} = parseArgs({options, strict:true, allowPositionals:false, tokens:true});
  requireCheck(tokens.length === 4 && names.every(k => values[k]) && values.preset &&
    ["software","macos-nv12","macos-p010le"].includes(values.preset),
    "Supply --flow PATH --check-hevc PATH --optiflow-bench PATH --preset software|macos-nv12|macos-p010le");
  const programs = Object.fromEntries(names.map(k => [k, fs.realpathSync(values[k])]));
  const identities = () => Object.fromEntries(names.map(k => [k, sha(programs[k], 2 * 1024 * MiB)]));
  const pins = identities();
  const root = fs.mkdtempSync(path.join(fs.realpathSync(os.tmpdir()), "flow-hevc-"));
  try {
    const evidence = rehearse(root, programs, values.preset);
    requireCheck(JSON.stringify(identities()) === JSON.stringify(pins), "Selected tool changed during rehearsal");
    return {...evidence, program_sha256:pins, platform:process.platform, arch:process.arch, node:process.version};
  } finally {
    fs.rmSync(root, {recursive:true, force:true});
  }
}

try {
  console.log(JSON.stringify(main(), null, 2));
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
