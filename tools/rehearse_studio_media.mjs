// Synthetic sources only. No caller-supplied media, command strings or discovered executables.
import {mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {requireCheck} from "./hevc_contract.mjs";
import {archiveAssignments, checkBranches, checkHandoff, importPolicy, isPin, syntheticStages} from "./studio_media_contract.mjs";
import {canonical, encoders, fileHash, fresh, invoke, local, probe, readJson, writeJson} from "./studio_local.mjs";

const args = process.argv.slice(2);
const [mode, binary, directory, output, installation, receipt, trust, candidate] = args;
const live = mode === "--execute-synthetic";
requireCheck((mode === "--preview" && args.length === 4) ||
  (live && args.length === 8 && isPin(receipt) && trust === "--acknowledge-trusted-unconfined" &&
    candidate === "--acknowledge-unqualified-candidate"),
  "Choose --preview FLOW TOOLS OUTPUT or --execute-synthetic FLOW TOOLS OUTPUT INSTALLATION SHA with both acknowledgements");
const flow = canonical(binary);
const call = (name, ...parameters) => invoke(flow, name, parameters);
const tools = encoders(directory, live);
const root = fresh(output, [flow, directory, ...(live ? [canonical(installation, true)] : [])]);
const project = join(root, "project"), preset = join(project, "studio.json");
let work = join(project, "work.json");
const guide = (...extra) => call("studio", "--preset", preset, "--work", work, ...extra);
const catalog = () => call("studio-catalog", "--preset", preset, "--selection", work);
const video = join(root, "synthetic.mp4"), audio = join(root, "synthetic.wav"), srt = join(root, "manual.srt");
const files = {clean_master: video, lyrics_bundle: srt, audio_bundle: audio};
const states = state => syntheticStages.map(() => state);
const branchRoot = row => join(project, "workspace", row.id + "-" + row.branch_sha256);
const note = message => console.error("Studio  " + message);

function fixtures() {
  note("Generating a two-second test pattern, test tone and manual subtitle cues");
  const encode = options => local(tools.ffmpeg.binary, ["-hide_banner", "-nostdin", "-loglevel", "error", "-n", ...options]);
  encode(["-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=2",
    "-ac", "2", "-c:a", "pcm_s16le", audio]);
  encode(["-f", "lavfi", "-i", "testsrc2=size=320x180:rate=24:duration=2", "-i", audio,
    "-map", "0:v:0", "-map", "1:a:0", "-c:v", "libx264", "-pix_fmt", "yuv420p",
    "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv",
    "-c:a", "aac", "-b:a", "128k", "-movflags", "+faststart", video]);
  writeFileSync(srt, "1\n00:00:00,100 --> 00:00:00,900\nFirst sample\n\n2\n00:00:01,050 --> 00:00:01,900\nSecond sample\n",
    {flag: "wx", mode: 0o600});
  const media = probe(tools.ffprobe.binary, video, true);
  requireCheck(importPolicy(media) === "aac_stream1" && media.streams[0].codec_name === "h264" &&
    media.streams[0].height === 180 && media.streams[0].width === 320 &&
    Number(media.streams[0].nb_read_frames) === 48, "Unexpected generated clip");
  return Object.fromEntries(syntheticStages.map(id => [id, fileHash(files[id])]));
}

function prepare() {
  const initial = guide();
  const before = checkBranches(initial, states("needs_preparation"));
  // Simulate an empty, interrupted preparation in our newly created workspace.
  mkdirSync(join(project, "workspace"), {mode: 0o700});
  mkdirSync(branchRoot(before.audio_bundle), {mode: 0o700});
  const interrupted = guide();
  requireCheck(interrupted.phase === "needs_attention" && interrupted.progress.needs_attention === 1 &&
    interrupted.stages.find(s => s.id === "audio_bundle")?.state === "preparation_interrupted",
    "Interrupted branch was not identified");
  const replacement = join(project, "retry.json");
  const recovery = call("studio-recover", "--preset", preset, "--work", work, "--stage", "audio_bundle",
    "--expect-plan-sha256", interrupted.plan_sha256, "--output", replacement);
  work = replacement;
  const current = guide();
  const after = checkBranches(current, states("needs_preparation"));
  requireCheck(recovery.previous_branch_sha256 === before.audio_bundle.branch_sha256 &&
    after.audio_bundle.branch_sha256 !== before.audio_bundle.branch_sha256 &&
    recovery.branch_sha256 === after.audio_bundle.branch_sha256 && recovery.work_sha256 === fileHash(work) &&
    after.clean_master.branch_sha256 === before.clean_master.branch_sha256 &&
    after.lyrics_bundle.branch_sha256 === before.lyrics_bundle.branch_sha256,
    "Recovery changed unrelated branches");
  canonical(branchRoot(before.audio_bundle), true);
  return checkBranches(guide("--expect-plan-sha256", current.plan_sha256), states("awaiting_approval_or_run"));
}

function execute(inputs) {
  const ready = prepare(), completed = {};
  let current;
  for (const [i, id] of syntheticStages.entries()) {
    note("Running synthetic " + id + " (" + (i + 1) + "/3)");
    const row = ready[id], folder = canonical(branchRoot(row), true);
    const path = canonical(join(folder, "native-plan.json")), plan = readJson(path);
    const approval = join(folder, "approval.json");
    requireCheck(row.directory === folder && row.plan === path && plan.schema_version === "flow.native-plan/v1" &&
      plan.plan_sha256 === row.native_plan_sha256 && plan.sources.length === 1 &&
      plan.sources[0].path.encoding === "utf8" && plan.sources[0].path.value === files[id] &&
      plan.sources[0].sha256 === inputs[id] && fileHash(files[id]) === inputs[id] &&
      plan.request.run_directory.value === join(folder, "run") &&
      plan.request.configuration.value === join(folder, "configuration.json") &&
      plan.request.cohort.value.startsWith(installation + "/") &&
      plan.request.provider_executable.value.startsWith(installation + "/"), "Unexpected synthetic plan binding");
    const approved = call("approve", "--plan", path, "--approved-by", "synthetic-rehearsal",
      trust, candidate, "--output", approval);
    requireCheck(approved.plan_sha256 === plan.plan_sha256 && approved.trusted_unconfined === true &&
      approved.unqualified_candidate === true, "Unexpected approval");
    const run = call("run", "--plan", path, "--approval", approval);
    requireCheck(run.schema_version === "flow.native-receipt/v1" && run.state === "complete" &&
      run.plan_sha256 === plan.plan_sha256 && isPin(run.acceptance_sha256) &&
      run.publication_authority === false && run.creative_approval_inferred === false, "Unexpected run receipt");
    completed[id] = run.acceptance_sha256;
    current = guide();
    const stages = checkBranches(current, syntheticStages.map(s => completed[s] ? "accepted" : "awaiting_approval_or_run"));
    for (const key of Object.keys(completed)) {
      requireCheck(stages[key].acceptance_sha256 === completed[key], "Run acceptance changed");
    }
  }
  return current;
}

function packageArchive(current) {
  note("Assigning accepted deliveries and verifying a moved archive");
  const inventory = catalog();
  const assignments = archiveAssignments(inventory, current);
  const selected = readJson(work);
  selected.handoff.assignments = assignments;
  work = join(project, "archive.json");
  writeJson(work, selected);
  const refreshed = guide(), assigned = catalog();
  requireCheck(assigned.catalog_sha256 !== inventory.catalog_sha256 &&
    JSON.stringify(assigned.members) === JSON.stringify(inventory.members) &&
    JSON.stringify(archiveAssignments(assigned, refreshed)) === JSON.stringify(assignments),
    "Changing archive assignments must retain accepted media");
  const target = join(root, "package"), moved = join(root, "moved-package");
  const packaged = guide("--expect-catalog-sha256", assigned.catalog_sha256, "--output-directory", target);
  const sha = fileHash(join(target, "manifest.json"));
  requireCheck(packaged.phase === "packaged_for_review" && packaged.package.manifest_sha256 === sha,
    "Unexpected package manifest");
  renameSync(target, moved);
  const options = ["--directory", moved, "--manifest-sha256", sha];
  const verification = call("studio-verify", ...options);
  const report = call("studio-report", ...options, "--output", join(root, "review.json"));
  checkHandoff(verification, report, assigned, sha, assignments.length);
  return {manifest_sha256: sha, catalog_sha256: assigned.catalog_sha256, accepted_stages: 3,
    file_count: verification.file_count, total_bytes: verification.total_bytes,
    remaining_actions: report.action_count, copied_bytes_verified: true};
}

const inputs = fixtures();
const starter = call("studio-init", "--work-id", "synthetic", "--output-directory", project,
  "--video", video, "--video-audio", "aac_stream1", "--language", "en", "--manual-srt", srt, "--audio", audio,
  "--creator", "Studio rehearsal", ...(live ? ["--tools-directory", directory, "--tools-version", "8.0.1",
    "--installation-root", installation, "--receipt-sha256", receipt] : []));
requireCheck(starter.schema_version === "flow.studio-starter/v1" && starter.installation_selected === live &&
  starter.provider_invoked === false && starter.publication_authorized === false, "Unexpected starter");
let result;
if (live) {
  result = packageArchive(execute(inputs));
} else {
  const preview = guide();
  checkBranches(preview, states("planned_only"));
  requireCheck(preview.phase === "preview_only", "Preview selected live processing");
  result = {accepted_stages: 0, planned_stages: 3, copied_bytes_verified: false};
}
for (const id of syntheticStages) requireCheck(fileHash(files[id]) === inputs[id], "Synthetic source changed");
for (const tool of Object.values(tools)) requireCheck(fileHash(tool.binary) === tool.sha256, "Selected tool changed");
const summary = {schema_version: "flow.synthetic-studio-rehearsal/v1", mode, inputs,
  provider_invoked: live, ...result, publication_authorized: false, release_qualified: false};
writeJson(join(root, "summary.json"), summary);
console.log(JSON.stringify(summary, null, 2));
