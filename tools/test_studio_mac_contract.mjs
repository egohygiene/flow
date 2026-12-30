// Portable checks over the checked-in project template, no real host or media.
import {readFileSync} from "node:fs";
import {document, requireCheck} from "./hevc_contract.mjs";
import {checkReadiness, pilotProject} from "./studio_mac_contract.mjs";

const original = readFileSync(new URL("../examples/passionate-upscale-project.json", import.meta.url), "utf8");
const template = document(original);
const hash = "c".repeat(64);
const nativePath = value => ({encoding: "utf8", value});
const selection = {video: "/media/example.mp4", installation: "/suite", receipt: hash, policy: "aac_stream1",
  tools: {ffmpeg: {binary: "/tools/ffmpeg", version: "8.0.1", sha256: hash},
    ffprobe: {binary: "/tools/ffprobe", version: "8.0.1-local", sha256: hash}},
  directory: "/tools", paths: {schema_version: "flow.upscale-path-resolution/v1",
    configuration_loaded: false, directories_created: false, project_id: template.project_id,
    workspace: {path: nativePath("/private/work")}, managed_cache_directory: {path: nativePath("/cache/aniflow")}}};
for (const policy of ["aac_stream1", "no_audio"]) {
  const p = pilotProject(template, {...selection, policy});
  const c = p.aniflow_configuration;
  requireCheck(p.video.value === selection.video && p.installation.receipt_sha256 === hash &&
    p.workspace.value === "/private/work" && c.tools.cache_directory === "/cache/aniflow" &&
    c.tools.no_download && c.tools.offline && p.allow_download === false && c.interpolation === null &&
    c.tool_pins.ffprobe.sha256 === hash && c.tool_pins.ffmpeg.executable === c.ffmpeg &&
    c.source_selection.no_audio === (policy === "no_audio") &&
    c.source_selection.audio_stream === (policy === "no_audio" ? null : 1) &&
    JSON.stringify(template) === JSON.stringify(document(original)), "Template or pilot selection drift");
}

let rejected = 0;
function refuse(action) {
  try { action(); } catch { rejected++; return; }
  throw new Error("Unexpected Mac pilot acceptance");
}
for (const override of [{receipt: "0".repeat(64)}, {receipt: "bad"}, {policy: "discard"},
  {paths: {...selection.paths, directories_created: true}}, {directory: "/other"},
  {tools: {...selection.tools, ffmpeg: {...selection.tools.ffmpeg, version: "8.0.10"}}}]) {
  refuse(() => pilotProject(template, {...selection, ...override}));
}

const envelope = {schema_version: "flow.command-result/v1", command: "upscale-readiness",
  exit_code: 9, outcome: "partial", diagnostics: [], result: {schema_version: "flow.upscale-readiness/v1",
    project_sha256: hash, ready_to_process: false, can_review_dependency_preparation: true,
    native_qualified: false, provider_invoked: false, media_inspected: false, selected_download: false,
    cache_written: false, checks: [{id: "selected_installation_and_original", state: "observed", file: {sha256: hash}}]}};
checkReadiness(9, envelope, hash);
checkReadiness(4, {...envelope, exit_code: 4, outcome: "unavailable", result: {...envelope.result,
  can_review_dependency_preparation: false, checks: [{id: "selected_installation_and_original", state: "blocked"}]}}, hash);
refuse(() => checkReadiness(9, envelope, "d".repeat(64)));
refuse(() => checkReadiness(0, envelope, hash));
for (const property of ["native_qualified", "ready_to_process", "provider_invoked", "selected_download", "cache_written"]) {
  refuse(() => checkReadiness(9, {...envelope, result: {...envelope.result, [property]: true}}, hash));
}
console.log("Mac project and readiness contracts passed, including " + rejected + " refusals");
