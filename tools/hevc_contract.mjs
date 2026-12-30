// Fixed, synthetic test cases. No returned command, path or provider chooses a process.
export function requireCheck(ok, message) {
  if (!ok) throw new Error(message);
}

export function document(text) {
  // Producers emit bounded JSON. Reject duplicate keys before JSON.parse discards them.
  const stack = [];
  for (let i = 0; i < text.length; i++) {
    if (text[i] === '"') {
      const start = i;
      while (++i < text.length && text[i] !== '"') if (text[i] === "\\") i++;
      let next = i + 1;
      while (next < text.length && /\s/.test(text[next])) next++;
      if (text[next] === ":") {
        const name = JSON.parse(text.slice(start, i + 1));
        const keys = stack.at(-1);
        requireCheck(keys && !keys.has(name), "Duplicate response key");
        keys.add(name);
      }
    } else if ("[{".includes(text[i])) {
      stack.push(text[i] === "{" ? new Set() : null);
      requireCheck(stack.length <= 32, "Response nesting exceeds limit");
    } else if ("]}".includes(text[i])) stack.pop();
  }
  return JSON.parse(text);
}

function digest(value) {
  return typeof value === "string" && /^[0-9a-f]{64}$/.test(value);
}

export function fixture(manifest, relative, actual, bytes) {
  const audio = relative === "inputs/landscape-motion.mp4";
  requireCheck(audio || relative === "negatives/video-only.mp4", "Unexpected fixture selection");
  const entries = audio ? manifest.inputs : manifest.negatives;
  requireCheck(manifest.schema === "optiflow.local-video-pack.v1" && manifest.complete === true &&
    manifest.profile === "quick" && manifest.native_qualification === false &&
    Array.isArray(entries), "Expected Optiflow quick pack");
  const matches = entries.filter(e => e.path === relative);
  const item = matches[0], info = item?.observed;
  requireCheck(matches.length === 1 && digest(actual) && item.sha256 === actual &&
    item.bytes === bytes && bytes > 0 && bytes <= 8 * 1024 * 1024 &&
    info?.frames === 60 && info.width === 128 && info.height === 72 && info.audio === audio,
    "Synthetic source identity or media evidence changed");
  return {source_sha256:actual, frames:60, streams:audio ? 2 : 1};
}

export function request(route, source, output) {
  requireCheck(["software", "macos-nv12", "macos-p010le"].includes(route), "Choose one explicit HEVC route");
  const preset = route === "software" ? {id:"hevc-software-quality", version:1} :
    {id:"hevc-macos-quality", version:1, pixel_format:route.slice(6)};
  return {schema_version:"flow.ffmpeg-pipeline/v1", source, steps:[{input:source, output, preset}]};
}

function exactPreset(actual, expected) {
  return actual && !Array.isArray(actual) && Object.keys(actual).length === Object.keys(expected).length &&
    Object.entries(expected).every(([k, v]) => actual[k] === v);
}

export function resolvePlan(envelope, query) {
  const plan = envelope?.result, contract = plan?.contract;
  requireCheck(envelope?.schema_version === "flow.command-result/v1" &&
    envelope.command === "ffmpeg-plan" && envelope.outcome === "complete" && envelope.exit_code === 0 &&
    Array.isArray(envelope.diagnostics) && !envelope.diagnostics.length &&
    plan?.schema_version === "flow.ffmpeg-plan/v1" && plan.source === query.source &&
    plan.media_inspected === false && plan.execution_authorized === false &&
    Array.isArray(plan.steps) && plan.steps.length === 1, "Unexpected plan result");
  requireCheck(contract?.provider === "renderflow" && contract.capability === "video.transcode.whole_file" &&
    contract.required_tool === "ffmpeg" && contract.provider_binding === null &&
    contract.execution === "unavailable" && contract.qualification === "unprobed" &&
    contract.fallback === "none" && contract.output?.tag === "hvc1" && contract.output.faststart === true &&
    contract.output.audio === "copy" && contract.output.subtitles === "copy" &&
    contract.output.publication === "validated_temporary_candidate_no_replace", "Provider contract changed");
  const [step] = plan.steps, expected = query.steps[0];
  const software = expected.preset.id === "hevc-software-quality";
  const preset = {...expected.preset, ...(software ? {crf:22} : {quality:65})};
  const settings = step.settings;
  requireCheck(step.index === 0 && step.depends_on === null && step.input === expected.input &&
    step.output === expected.output && exactPreset(step.preset, preset), "Plan step differs from request");
  requireCheck(software ?
    settings?.encoder === "libx265" && settings.speed === "slow" && settings.pixel_format === "yuv420p10le" &&
      settings.bit_depth === 10 && settings.crf === preset.crf && !Object.hasOwn(settings, "quality") :
    settings?.encoder === "hevc_videotoolbox" && settings.pixel_format === preset.pixel_format &&
      settings.bit_depth === (preset.pixel_format === "nv12" ? 8 : 10) &&
      settings.quality === preset.quality && !Object.hasOwn(settings, "crf"),
    "Wrong effective encoder settings");
  return preset;
}

export function candidate(report, preset, source) {
  requireCheck(report?.schema === "renderflow.hevc-candidate-check/v1" &&
    report.published === false, "Expected a discarded candidate");
  return validateMedia(report, preset, source);
}

function validateMedia(report, preset, source) {
  const format = preset.pixel_format === "nv12" ? "yuv420p" : "yuv420p10le";
  const version = v => typeof v === "string" && v.length <= 512 && v.trim() && !/[\u0000-\u001f]/.test(v);
  requireCheck(exactPreset(report.preset, preset) &&
    report.source_sha256 === source.source_sha256 && report.frames === source.frames &&
    report.streams === source.streams && report.decoded_pixel_format === format &&
    digest(report.candidate_sha256) && report.candidate_sha256 !== source.source_sha256 &&
    digest(report.argv_sha256) && version(report.ffmpeg) && version(report.ffprobe),
    "Candidate evidence differs");
  return {...source, candidate_sha256:report.candidate_sha256, argv_sha256:report.argv_sha256,
    decoded_pixel_format:format, ffmpeg:report.ffmpeg, ffprobe:report.ffprobe, published:report.published};
}

function checkedEnvelope(envelope, schema) {
  requireCheck(envelope?.schema_version === "flow.command-result/v1" &&
    envelope.command === "ffmpeg-export" && envelope.outcome === "complete" &&
    envelope.exit_code === 0 && Array.isArray(envelope.diagnostics) && !envelope.diagnostics.length &&
    envelope.result?.schema_version === schema && digest(envelope.result.approval_sha256),
    "Unexpected export envelope");
  return envelope.result;
}

export function checkPreview(envelope, step, expected) {
  const result = checkedEnvelope(envelope, "flow.hevc-preview/v1"), job = result.job;
  requireCheck(result.executed === false && job?.schema_version === "flow.hevc-job/v1" &&
    job.destination === "new_file_only" && job.execution === "trusted_unconfined_local_candidate" &&
    JSON.stringify(job.step) === JSON.stringify(step) &&
    job.provider === expected.provider && job.tools_directory === expected.directory &&
    digest(expected.request) && job.request_sha256 === expected.request &&
    ["source_sha256","provider_sha256","ffmpeg_sha256","ffprobe_sha256"].every(k =>
      digest(expected[k]) && job.identities?.[k] === expected[k]), "Export preview differs from fixture");
  return result;
}

export function checkExport(envelope, preview, observed, retainedHash) {
  const result = checkedEnvelope(envelope, "flow.hevc-result/v1");
  const {step, identities} = preview.job, receipt = result.receipt;
  requireCheck(result.executed === true && result.approval_sha256 === preview.approval_sha256 &&
    JSON.stringify(result.job) === JSON.stringify(preview.job) &&
    receipt?.schema === "renderflow.hevc-export/v1" && receipt.published === true &&
    receipt.source === step.input && receipt.output === step.output &&
    receipt.ffmpeg_sha256 === identities.ffmpeg_sha256 && receipt.ffprobe_sha256 === identities.ffprobe_sha256 &&
    receipt.candidate_sha256 === retainedHash && result.output_sha256 === retainedHash &&
    JSON.stringify(receipt.checks) === JSON.stringify(
      ["container","faststart","hevc_hvc1","packet_timing","copied_streams","decode"]),
    "Export receipt differs from the reviewed job or retained file");
  return {...validateMedia(receipt, step.preset, observed), ffmpeg_sha256:receipt.ffmpeg_sha256,
    ffprobe_sha256:receipt.ffprobe_sha256, approval_sha256:result.approval_sha256};
}
