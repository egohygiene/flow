// Run explicitly selected, trusted local development tools on a fresh Optiflow pack.
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import {parseArgs, TextDecoder} from "node:util";
import {candidate, checkExport, checkPreview, document, fixture, request, requireCheck, resolvePlan} from "./hevc_contract.mjs";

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

function run(label, program, args, cwd, expectedStatus = 0) {
  const env = Object.fromEntries(["HOME","PATH","LANG","LC_ALL","TMPDIR","USER"]
    .filter(k => process.env[k]).map(k => [k, process.env[k]]));
  const result = spawnSync(program, args, {cwd, env, shell:false, timeout:600000,
    maxBuffer:MiB, stdio:["ignore","pipe","pipe"]});
  requireCheck(!result.error && !result.signal && result.status === expectedStatus,
    label + " failed (" + (result.error?.code || result.signal || result.status) + "). " +
    decoder.decode(result.stderr ?? new Uint8Array()).slice(0, 500));
  return document(decoder.decode(result.stdout));
}

function absent(file) {
  requireCheck(!fs.lstatSync(file, {throwIfNoEntry:false}), "Planned destination was created");
}

function exportFixture(root, programs, file, step, observed) {
  const provider = programs.renderflow, directory = programs["tools-directory"];
  const expected = {provider, directory, provider_sha256:sha(provider, 1024 * MiB),
    request:sha(file, MiB), source_sha256:observed.source_sha256};
  for (const tool of ["ffmpeg","ffprobe"]) {
    expected[tool + "_sha256"] = sha(fs.realpathSync(path.join(directory, tool)), 1024 * MiB);
  }
  const args = ["ffmpeg-export","--request",file,"--provider-executable",provider,
    "--tools-directory",directory,"--format","json"];
  const preview = checkPreview(run("Preview", programs.flow, args, root), step, expected);
  absent(step.output);
  const approve = pin => [...args,"--approve-sha256",pin,"--acknowledge-trusted-unconfined",
    "--acknowledge-unqualified-candidate"];
  const refuse = (pin, code) => {
    const result = run("Negative export", programs.flow, approve(pin), root, 3);
    requireCheck(result.command === "ffmpeg-export" && result.outcome === "refused" &&
      result.exit_code === 3 && result.diagnostics?.[0]?.code === code, "Unexpected export refusal");
  };
  const pin = preview.approval_sha256;
  refuse((pin[0] === "0" ? "1" : "0") + pin.slice(1), "stale_plan");
  absent(step.output);
  const envelope = run("Synthetic export", programs.flow, approve(pin), root);
  const current = () => sha(step.output, 8 * MiB);
  const retained = current();
  const checked = checkExport(envelope, preview, observed, retained);
  refuse(pin, "invalid_input");
  requireCheck(current() === retained, "Existing output changed");
  return {...checked, stale_approval_refused:true, existing_output_preserved:true};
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
    if (programs.renderflow) {
      checked.push({fixture:relative, ...exportFixture(root, programs, file, plan.result.steps[0], observed)});
    } else {
      const report = run("Renderflow " + route, programs["check-hevc"], [source, JSON.stringify(selected)], root);
      checked.push({fixture:relative, ...candidate(report, selected, observed)});
    }
  }
  for (const [i, item] of cases.entries()) {
    const output = path.join(root, "planned " + i + ".mp4");
    if (programs.renderflow) {
      requireCheck(sha(output, 8 * MiB) === checked[i].candidate_sha256, "Temporary output changed");
    } else absent(output);
    requireCheck(sha(item.source, 8 * MiB) === item.observed.source_sha256, "Source changed during check");
  }
  requireCheck(sha(manifestFile, MiB) === manifestHash, "Pack manifest changed");
  requireCheck(checked[0].ffmpeg === checked[1].ffmpeg && checked[0].ffprobe === checked[1].ffprobe,
    "Encoder or probe version changed between cases");
  if (programs.renderflow) {
    requireCheck(checked[0].ffmpeg_sha256 === checked[1].ffmpeg_sha256 &&
      checked[0].ffprobe_sha256 === checked[1].ffprobe_sha256, "Tool changed between exports");
    return {schema_version:"flow.hevc-export-rehearsal/v1", preset:selected, cases:checked,
      manifest_sha256:manifestHash, inputs_unchanged:true, temporary_exports:2,
      uploaded:false, release_qualified:false};
  }
  return {schema_version:"flow.hevc-rehearsal/v1", preset:selected, cases:checked,
    manifest_sha256:manifestHash, inputs_unchanged:true, published:false, release_qualified:false};
}

function main() {
  const paths = ["flow","check-hevc","optiflow-bench","renderflow","tools-directory"];
  const options = Object.fromEntries([...paths, "preset"].map(name => [name, {type:"string"}]));
  options["export-synthetic-only"] = {type:"boolean"};
  const {values, tokens} = parseArgs({options, strict:true, allowPositionals:false, tokens:true});
  const exporting = values["export-synthetic-only"] === true;
  const names = ["flow", "optiflow-bench", ...(exporting ? ["renderflow","tools-directory"] : ["check-hevc"])];
  requireCheck(tokens.length === (exporting ? 6 : 4) && names.every(k => values[k]) &&
    ["software","macos-nv12","macos-p010le"].includes(values.preset),
    "Supply --flow, --optiflow-bench and --preset, plus either --check-hevc or " +
    "--export-synthetic-only --renderflow PATH --tools-directory DIR");
  const programs = Object.fromEntries(names.map(k => [k, fs.realpathSync(values[k])]));
  const identities = () => Object.fromEntries(names.filter(k => k !== "tools-directory")
    .map(k => [k, sha(programs[k], 2 * 1024 * MiB)]));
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
