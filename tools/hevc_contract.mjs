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

export function selectedControl(route, {crf, quality}) {
  const software = route === "software";
  requireCheck(software || route === "macos-nv12" || route === "macos-p010le", "Choose one explicit HEVC route");
  requireCheck((software ? quality : crf) === undefined, "Control belongs to a different encoder");
  const raw = software ? crf : quality;
  if (raw === undefined) return {};
  const value = Number(raw);
  requireCheck(typeof raw === "string" && /^(0|[1-9][0-9]{0,2})$/.test(raw) &&
    (software ? value <= 51 : value >= 1 && value <= 100), "Expected CRF 0–51 or Mac quality 1–100");
  return software ? {crf:value} : {quality:value};
}

export function exportMetrics(sourceBytes, outputBytes, elapsedMs) {
  requireCheck([sourceBytes, outputBytes].every(n => Number.isSafeInteger(n) && n > 0 && n <= 8 * 1024 * 1024) &&
    Number.isFinite(elapsedMs) && elapsedMs >= 0 && Number.isSafeInteger(Math.round(elapsedMs)),
    "Missing or invalid export measurement");
  return {source_bytes:sourceBytes, output_bytes:outputBytes, bytes_saved:sourceBytes - outputBytes,
    export_elapsed_ms:Math.round(elapsedMs)};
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

function effectivePreset(preset) {
  return {...(preset.id === "hevc-software-quality" ? {crf:22} : {quality:65}), ...preset};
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
  const preset = effectivePreset(expected.preset);
  requireCheck([1, 2].includes(expected.receipt_version ?? 1) &&
    step.receipt_version === (expected.receipt_version === 2 ? 2 : undefined) &&
    (software ? !Object.hasOwn(preset,"quality") : !Object.hasOwn(preset,"crf")) &&
    (software ? Number.isInteger(preset.crf) && preset.crf >= 0 && preset.crf <= 51 :
      Number.isInteger(preset.quality) && preset.quality >= 1 && preset.quality <= 100),
    "Unexpected receipt version or encoder control");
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

const requiredChecks = ["container","faststart","hevc_hvc1","packet_timing","copied_streams","decode"];

export function checkPackTools(manifest, expected) {
  const tools = manifest?.tools;
  const pins = {};
  for (const name of ["ffmpeg","ffprobe"]) {
    const key = name + "_sha256";
    pins[key] = tools?.[name]?.sha256;
    requireCheck(digest(pins[key]) && (!expected || expected[key] === pins[key]),
      "Optiflow generator identity differs from the selected " + name);
  }
  return pins;
}

export function candidate(report, preset, source, input, tools) {
  requireCheck(report?.schema === "renderflow.hevc-candidate-check/v1" &&
    typeof input === "string" && input.startsWith("/") && report.source === input && report.output === null &&
    ["ffmpeg_sha256","ffprobe_sha256"].every(k => digest(tools?.[k]) && report[k] === tools[k]) &&
    JSON.stringify(report.checks) === JSON.stringify(requiredChecks) &&
    report.published === false, "Expected a discarded candidate from the selected source and tools");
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

function smallDelta(value) {
  return Number.isSafeInteger(value) && value >= 0 && value <= 1000;
}

// Independent expectations for the two quick pack sources only.
function checkMeasurements(receipt, step, observed, probe) {
  const m = receipt.measurements, tools = probe?.toolchain;
  requireCheck(probe?.status === "ready" && exactPreset(probe.preset, step.preset) &&
    receipt.host_os === probe.host_os && receipt.host_arch === probe.host_arch &&
    receipt.encoder === step.settings.encoder && receipt.input_pixel_format === step.settings.pixel_format &&
    receipt.fallback === "none" && receipt.release_qualified === false &&
    ["ffmpeg","ffprobe","ffmpeg_sha256","ffprobe_sha256"].every(k => receipt[k] === tools?.[k]),
    "Probe and export differ");
  requireCheck(m?.width === 128 && m.height === 72 && m.source_pixel_format === "yuv420p" &&
    m.sample_aspect_ratio === "1:1" && m.field_order === "progressive" && m.color_range === "tv" &&
    m.color_space === "bt709" && m.color_transfer === "bt709" && m.color_primaries === "bt709" &&
    Number.isSafeInteger(m.preserved_tags) && m.preserved_tags >= 0 &&
    smallDelta(Math.abs(m.source_duration_us - 2000000)) && Number.isSafeInteger(m.source_duration_us) &&
    Number.isSafeInteger(m.output_duration_us) && smallDelta(Math.abs(m.output_duration_us - m.source_duration_us)) &&
    Array.isArray(m.tracks) && m.tracks.length === observed.streams &&
    m.tracks.every((track, i) => smallDelta(track.max_pts_delta_us) && smallDelta(track.max_duration_delta_us) &&
      (i === 0 ? track.source_codec === "h264" && track.output_codec === "hevc" &&
        track.packets === observed.frames : i === 1 && track.source_codec === "aac" &&
        track.output_codec === "aac" && Number.isSafeInteger(track.packets) && track.packets > 0)),
    "Wrong synthetic media measurements");
  return {measurements:m, encoder:receipt.encoder, input_pixel_format:receipt.input_pixel_format,
    host_os:receipt.host_os, host_arch:receipt.host_arch, fallback:"none", release_qualified:false};
}

export function checkExport(envelope, preview, observed, retainedHash, probe) {
  const result = checkedEnvelope(envelope, "flow.hevc-result/v1");
  const {step, identities} = preview.job, receipt = result.receipt;
  const measured = step.receipt_version === 2;
  requireCheck(result.executed === true && result.approval_sha256 === preview.approval_sha256 &&
    JSON.stringify(result.job) === JSON.stringify(preview.job) &&
    receipt?.schema === (measured ? "renderflow.hevc-export/v2" : "renderflow.hevc-export/v1") && receipt.published === true &&
    receipt.source === step.input && receipt.output === step.output &&
    receipt.ffmpeg_sha256 === identities.ffmpeg_sha256 && receipt.ffprobe_sha256 === identities.ffprobe_sha256 &&
    receipt.candidate_sha256 === retainedHash && result.output_sha256 === retainedHash &&
    JSON.stringify(receipt.checks) === JSON.stringify(requiredChecks),
    "Export receipt differs from the reviewed job or retained file");
  const details = measured ? checkMeasurements(receipt, step, observed, probe) : {};
  return {...validateMedia(receipt, step.preset, observed), ...details, ffmpeg_sha256:receipt.ffmpeg_sha256,
    ffprobe_sha256:receipt.ffprobe_sha256, approval_sha256:result.approval_sha256};
}

function probeEnvelope(envelope, schema, unavailable = false) {
  requireCheck(envelope?.schema_version === "flow.command-result/v1" && envelope.command === "ffmpeg-probe" &&
    envelope.outcome === (unavailable ? "unavailable" : "complete") && envelope.exit_code === (unavailable ? 4 : 0) &&
    Array.isArray(envelope.diagnostics) && !envelope.diagnostics.length &&
    envelope.result?.schema_version === schema && digest(envelope.result.approval_sha256) &&
    envelope.result.export_authorized === false, "Unexpected readiness envelope");
  return envelope.result;
}

export function checkProbePreview(envelope, step, expected) {
  const result = probeEnvelope(envelope, "flow.hevc-probe-preview/v1"), job = result.job;
  requireCheck(result.executed === false && job?.schema_version === "flow.hevc-probe-job/v1" &&
    job.execution === "trusted_unconfined_local_candidate" && job.fallback === "none" &&
    job.sample === "two_generated_frames_320x240" && job.media_access_requested === false &&
    job.output_requested === false && job.step_index === 0 && exactPreset(job.preset, step.preset) &&
    JSON.stringify(job.settings) === JSON.stringify(step.settings) &&
    job.provider === expected.provider && job.tools_directory === expected.directory &&
    digest(expected.request) && job.request_sha256 === expected.request &&
    Object.keys(job.identities ?? {}).length === 3 &&
    ["provider_sha256","ffmpeg_sha256","ffprobe_sha256"].every(k =>
      digest(expected[k]) && job.identities[k] === expected[k]), "Probe preview differs from selection");
  return result;
}

export function checkProbe(envelope, preview, host) {
  const unavailable = envelope?.result?.status === "unavailable";
  const result = probeEnvelope(envelope, "flow.hevc-probe-result/v1", unavailable);
  const r = result.report, {job} = preview;
  requireCheck(result.executed === true && result.release_qualified === false &&
    result.approval_sha256 === preview.approval_sha256 && JSON.stringify(result.job) === JSON.stringify(job) &&
    r?.schema === "renderflow.hevc-readiness/v1" && r.status === result.status &&
    r.host_os === host && typeof r.host_arch === "string" && /^[a-zA-Z0-9_]{1,64}$/.test(r.host_arch) &&
    r.fallback === "none" && r.published === false && r.release_qualified === false &&
    exactPreset(r.preset, job.preset) && r.encoder === job.settings.encoder &&
    r.input_pixel_format === job.settings.pixel_format, "Readiness evidence differs from selection");
  const tools = r.toolchain, sample = r.sample;
  const unsupported = r.encoder === "hevc_videotoolbox" && host !== "macos";
  if (unsupported || tools === null) {
    requireCheck(unavailable && tools === null && sample === null &&
      r.reason === (unsupported ? "unsupported_host" : "tools_unavailable"), "Unexpected host or tool status");
  } else {
    requireCheck(["ffmpeg","ffprobe"].every(k => typeof tools?.[k] === "string" && tools[k].trim() &&
      tools[k + "_sha256"] === job.identities[k + "_sha256"]), "Readiness tool changed");
    if (unavailable) {
      requireCheck(sample === null && ["encoder_or_format_unavailable","initialization_failed",
        "sample_validation_failed","tool_changed"].includes(r.reason), "Unexpected probe failure");
    } else {
      requireCheck(r.status === "ready" && r.reason === null && sample?.width === 320 && sample.height === 240 &&
        sample.frames === 2 && digest(sample.candidate_sha256) &&
        sample.decoded_pixel_format === (r.input_pixel_format === "nv12" ? "yuv420p" : "yuv420p10le"),
        "Incorrect readiness sample");
    }
  }
  return r;
}

// Bind the measured child report back to the checkout and explicit route.
export function checkRehearsal(report, exit, route, control, pins) {
  const expected = effectivePreset({...request(route, "in", "out").steps[0].preset, ...control});
  const probe = report?.probe?.report;
  requireCheck(report?.schema_version === "flow.hevc-export-rehearsal/v2" &&
    report.uploaded === false && report.release_qualified === false && report.inputs_unchanged === true &&
    exactPreset(report.preset, expected) && exactPreset(probe?.preset, expected) &&
    report.probe.provider_sha256 === pins.renderflow && probe.fallback === "none" &&
    digest(report.manifest_sha256) && Array.isArray(report.cases) &&
    ["flow","renderflow","optiflow-bench"].every(k => digest(pins[k]) &&
      report.program_sha256?.[k] === pins[k]), "Rehearsal differs from selected tools or preset");
  if (report.status === "unavailable") {
    requireCheck(exit === 4 && probe.status === "unavailable" && typeof probe.reason === "string" &&
      probe.reason.trim() && report.temporary_exports === 0 && report.cases.length === 0,
      "Invalid unavailable rehearsal");
  } else {
    requireCheck(exit === 0 && report.status === "complete" && probe.status === "ready" &&
      report.probe_approval_refused_for_export === true && report.temporary_exports === 2 &&
      report.cases.length === 2 && ["inputs/landscape-motion.mp4","negatives/video-only.mp4"]
        .every((name,i) => report.cases[i]?.fixture === name &&
          report.cases[i].stale_approval_refused === true && report.cases[i].existing_output_preserved === true),
      "Incomplete two-case rehearsal");
  }
  return report;
}
