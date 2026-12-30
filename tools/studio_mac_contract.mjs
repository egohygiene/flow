// Freeze the existing v1 offline pilot template. Aniflow owns admission and execution.
import {requireCheck} from "./hevc_contract.mjs";
import {isPin} from "./studio_media_contract.mjs";

const native = value => ({encoding: "utf8", value});
export function pilotProject(template, selection) {
  const {video, policy, installation, receipt, tools, directory, paths} = selection;
  requireCheck(template.schema_version === "flow.upscale-project/v1" &&
    template.aniflow_configuration.schema === "aniflow.managed-music-video/v1" &&
    template.aniflow_configuration.output_scale === 2 &&
    template.aniflow_configuration.interpolation === null && template.allow_download === false &&
    isPin(receipt) && receipt !== "0".repeat(64) && ["no_audio", "aac_stream1"].includes(policy) &&
    paths.schema_version === "flow.upscale-path-resolution/v1" && paths.directories_created === false &&
    paths.configuration_loaded === false && paths.project_id === template.project_id &&
    paths.workspace.path.encoding === "utf8" && paths.managed_cache_directory.path.encoding === "utf8",
    "Expected a real receipt, current path resolution and the plain 2x template");
  const project = JSON.parse(JSON.stringify(template));
  project.installation = {root: native(installation), receipt_sha256: receipt};
  project.video = native(video);
  project.workspace = paths.workspace.path;
  project.tool_directories = [native(directory)];
  const config = project.aniflow_configuration;
  config.tools.cache_directory = paths.managed_cache_directory.path.value;
  config.tools.no_download = true;
  config.tools.offline = true;
  config.source_selection = {video_stream: 0, audio_stream: policy === "no_audio" ? null : 1,
    no_audio: policy === "no_audio", discard_streams: [], audio_extent: null};
  config.tool_pins = {};
  for (const name of ["ffmpeg", "ffprobe"]) {
    const tool = tools[name];
    requireCheck(typeof tool.version === "string" && /^8\.0\.1(?:-|$)/.test(tool.version) &&
      tool.binary === directory + "/" + name && isPin(tool.sha256), "Expected selected 8.0.1 binaries and pins");
    config[name] = tool.binary;
    config.tool_pins[name] = {executable: tool.binary, version: "8.0.1", sha256: tool.sha256};
  }
  requireCheck(!JSON.stringify(project).includes("REPLACE_WITH"), "Unresolved project placeholder");
  return project;
}

export function checkReadiness(status, envelope, sourceHash) {
  const r = envelope.result, blocked = status === 4;
  requireCheck([4, 9].includes(status) && envelope.schema_version === "flow.command-result/v1" &&
    envelope.command === "upscale-readiness" && envelope.exit_code === status &&
    envelope.outcome === (blocked ? "unavailable" : "partial") && envelope.diagnostics?.length === 0 &&
    r?.schema_version === "flow.upscale-readiness/v1" && isPin(r.project_sha256) &&
    r.can_review_dependency_preparation === !blocked && r.ready_to_process === false &&
    r.native_qualified === false && r.provider_invoked === false && r.selected_download === false &&
    r.media_inspected === false && r.cache_written === false && Array.isArray(r.checks) &&
    r.checks.some(s => s.state === "blocked") === blocked,
    "Expected only blocked or pending local upscale checks");
  const original = r.checks.find(s => s.id === "selected_installation_and_original");
  requireCheck(original && ((blocked && original.state === "blocked") ||
    (original.state === "observed" && original.file?.sha256 === sourceHash)), "Unexpected selected original");
  return r;
}
