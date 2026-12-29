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
  const format = preset.pixel_format === "nv12" ? "yuv420p" : "yuv420p10le";
  const version = v => typeof v === "string" && v.length <= 512 && v.trim() && !/[\u0000-\u001f]/.test(v);
  requireCheck(report?.schema === "renderflow.hevc-candidate-check/v1" &&
    report.published === false && exactPreset(report.preset, preset) &&
    report.source_sha256 === source.source_sha256 && report.frames === source.frames &&
    report.streams === source.streams && report.decoded_pixel_format === format &&
    digest(report.candidate_sha256) && report.candidate_sha256 !== source.source_sha256 &&
    digest(report.argv_sha256) && version(report.ffmpeg) && version(report.ffprobe),
    "Disposable candidate evidence differs");
  return {...source, candidate_sha256:report.candidate_sha256, argv_sha256:report.argv_sha256,
    decoded_pixel_format:format, ffmpeg:report.ffmpeg, ffprobe:report.ffprobe, published:false};
}
