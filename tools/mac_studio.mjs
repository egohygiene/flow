// Repository-local source install and read-only media pilot for a Mac.
import {chmodSync, constants, copyFileSync, lstatSync, mkdirSync, statfsSync} from "node:fs";
import {dirname, join, resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {document, requireCheck} from "./hevc_contract.mjs";
import {importPolicy, isPin} from "./studio_media_contract.mjs";
import {checkReadiness, pilotProject} from "./studio_mac_contract.mjs";
import {canonical, encoders, fileHash, fresh, invoke, probe, readJson, runLocal, writeJson} from "./studio_local.mjs";

requireCheck(process.platform === "darwin" && ["arm64", "x64"].includes(process.arch),
  "Use the Mac pilot on Apple Silicon or Intel macOS");
requireCheck(typeof statfsSync === "function", "Use Node 18.15 or later");
const repo = canonical(dirname(dirname(fileURLToPath(import.meta.url))), true);
const cache = join(repo, ".cache", "flow"), prefix = join(cache, "studio");
const binary = join(prefix, "bin", "flow"), record = join(prefix, "install.json");
const args = process.argv.slice(2);
const [mode, videoPath, toolPath, output, installationPath, receipt] = args;

function privateParent(dir) {
  try { mkdirSync(dir, {mode: 0o700}); }
  catch (error) { if (error.code !== "EEXIST") throw error; }
  return canonical(dir, true);
}

function installed() {
  const value = readJson(record);
  requireCheck(value.schema_version === "flow.local-mac-install/v1" && value.arch === process.arch &&
    value.executable === binary && value.sha256 === fileHash(binary) && value.release_qualified === false,
    "Review the existing private installation and its receipt before use");
  return value;
}

function install() {
  const build = canonical(join(repo, "target", "debug", "flow"));
  const sha256 = fileHash(build);
  privateParent(dirname(cache));
  privateParent(cache);
  if (lstatSync(prefix, {throwIfNoEntry: false})) {
    const value = installed();
    requireCheck(value.sha256 === sha256, "A different local build exists. Move the old studio folder aside first");
    return value;
  }
  fresh(prefix, [build]);
  mkdirSync(dirname(binary), {mode: 0o700});
  copyFileSync(build, binary, constants.COPYFILE_EXCL);
  chmodSync(binary, 0o700);
  requireCheck(fileHash(binary) === sha256, "Installed bytes differ from the reviewed local build");
  const version = invoke(binary, "version", []);
  requireCheck(version.command_contract === "flow.command-result/v1" && version.release_qualified === false,
    "Unexpected Flow version response");
  const example = name => join(repo, "examples", "publishing", name + ".json");
  const smoke = invoke(binary, "studio", ["--preset", example("studio"), "--work", example("work")]);
  requireCheck(smoke.schema_version === "flow.studio-guide/v1" && smoke.phase === "preview_only" &&
    smoke.provider_invoked === false && smoke.progress.total === 4 && smoke.progress.accepted === 0,
    "Installed Studio preview failed");
  writeJson(record, {schema_version: "flow.local-mac-install/v1", arch: process.arch, sha256,
    executable: binary, package: version.package, release_qualified: false});
  return installed();
}

function pilot(upscale) {
  const app = installed();
  const video = canonical(videoPath), directory = canonical(toolPath, true);
  requireCheck(/\.mp4$/i.test(video) && lstatSync(video).size > 0, "Select a nonempty MP4 file");
  const tools = encoders(directory, upscale);
  const installation = upscale ? canonical(installationPath, true) : null;
  const original = fileHash(video);
  const media = probe(tools.ffprobe.binary, video);
  const policy = importPolicy(media);
  const stream = media.streams[0], duration = Number(media.format?.duration);
  requireCheck(Number.isSafeInteger(stream.width) && stream.width > 0 &&
    Number.isSafeInteger(stream.height) && stream.height > 0 && Number.isFinite(duration) && duration > 0,
    "Expected measurable video geometry and duration");
  const root = fresh(output, [video, directory, prefix, ...(upscale ? [installation] : [])]);
  const disk = statfsSync(root, {bigint: true});
  const summary = {schema_version: "flow.local-mac-pilot/v1", mode, source_sha256: original,
    source_bytes: lstatSync(video).size, stored_width: stream.width, stored_height: stream.height,
    duration_seconds: duration, video_codec: stream.codec_name, audio: policy,
    available_bytes_at_inspection: String(disk.bavail * disk.bsize), space_reserved: false,
    flow_sha256: app.sha256, encoders: tools, provider_invoked: false, download_authorized: false,
    processed: false, publication_authorized: false, release_qualified: false};
  if (!upscale) {
    const project = join(root, "project");
    const starter = invoke(binary, "studio-init", ["--work-id", "video-pilot", "--output-directory", project,
      "--video", video, "--video-audio", policy]);
    requireCheck(starter.installation_selected === false && starter.provider_invoked === false,
      "Unexpected pilot installation");
    const guide = invoke(binary, "studio", ["--preset", join(project, "studio.json"), "--work", join(project, "work.json")]);
    requireCheck(guide.phase === "preview_only" && guide.approval_created === false && guide.provider_invoked === false &&
      guide.stages.length === 1 && guide.stages[0].id === "clean_master" &&
      guide.selection.steps[0].source_profile === "source-video-import-v1", "Unexpected import preview");
    writeJson(join(root, "preview.json"), guide);
    summary.phase = guide.phase;
  } else {
    const template = readJson(join(repo, "examples", "passionate-upscale-project.json"));
    const paths = invoke(binary, "upscale-paths", ["--project-directory", root, "--project-id", template.project_id,
      "--workspace", join(root, "upscale-workspace")]);
    const project = pilotProject(template, {video, policy, installation, receipt, tools, directory, paths});
    const cachePath = project.aniflow_configuration.tools.cache_directory;
    requireCheck(resolve(cachePath) === cachePath && cachePath !== root && !cachePath.startsWith(root + "/") &&
      !root.startsWith(cachePath + "/"), "Select a separate managed cache");
    const file = join(root, "upscale.json");
    writeJson(file, project);
    const result = runLocal(binary, ["upscale-readiness", "--project", file, "--format", "json"], 900000, [4, 9]);
    const readiness = checkReadiness(result.status, document(result.stdout), original);
    writeJson(join(root, "readiness.json"), readiness);
    summary.phase = result.status === 4 ? "blocked" : "pending_native_checks";
    summary.readiness_exit = result.status;
    summary.blockers = readiness.checks.filter(row => row.state === "blocked").map(row => row.id);
    summary.project_file_sha256 = fileHash(file);
    if (result.status === 4) process.exitCode = 4;
  }
  requireCheck(original === fileHash(video) && app.sha256 === fileHash(binary) &&
    Object.values(tools).every(t => fileHash(t.binary) === t.sha256), "A selected input changed during the pilot");
  writeJson(join(root, "pilot.json"), summary);
  return summary;
}

if (mode === "--install" && args.length === 1) {
  console.log(JSON.stringify(install(), null, 2));
} else {
  requireCheck((mode === "--preview" && args.length === 4) ||
    (mode === "--upscale" && args.length === 6 && isPin(receipt) && receipt !== "0".repeat(64)),
    "Choose --install, --preview VIDEO TOOLS OUTPUT or --upscale VIDEO TOOLS OUTPUT INSTALLATION RECEIPT_SHA256");
  console.log(JSON.stringify(pilot(mode === "--upscale"), null, 2));
}
