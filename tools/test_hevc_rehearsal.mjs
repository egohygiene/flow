import assert from "node:assert/strict";
import test from "node:test";
import {candidate, checkRehearsal, exportMetrics, selectedControl, checkPackTools, checkExport, checkPreview, checkProbe, checkProbePreview, document, fixture, request, resolvePlan} from "./hevc_contract.mjs";

const audio = "inputs/landscape-motion.mp4", silent = "negatives/video-only.mp4";
const sha = "a".repeat(64);
const toolPins = {ffmpeg_sha256:"e".repeat(64), ffprobe_sha256:"f".repeat(64)};
function pack(path) {
  const withAudio = path === audio;
  return {schema:"optiflow.local-video-pack.v1", profile:"quick", complete:true, native_qualification:false,
    [withAudio ? "inputs" : "negatives"]:[{path, sha256:sha, bytes:321,
      observed:{frames:60, width:128, height:72, audio:withAudio}}]};
}

function scenario(route) {
  const query = request(route, "/data/video 夢/in.mp4", "/data/next.mp4");
  const pixel = route === "macos-nv12" ? "nv12" : "p010le";
  const preset = route === "software" ? {id:"hevc-software-quality",version:1,crf:22} :
    {id:"hevc-macos-quality",version:1,quality:65,pixel_format:pixel};
  const settings = route === "software" ?
    {encoder:"libx265",speed:"slow",crf:22,pixel_format:"yuv420p10le",bit_depth:10} :
    {encoder:"hevc_videotoolbox",quality:65,pixel_format:pixel,bit_depth:pixel === "nv12" ? 8 : 10};
  const contract = {provider:"renderflow", capability:"video.transcode.whole_file", required_tool:"ffmpeg",
    provider_binding:null, execution:"unavailable", qualification:"unprobed", fallback:"none",
    output:{tag:"hvc1",faststart:true,audio:"copy",subtitles:"copy",
      publication:"validated_temporary_candidate_no_replace"}};
  const step = {input:"/data/video 夢/in.mp4",output:"/data/next.mp4",preset,settings,index:0,depends_on:null};
  const plan = {schema_version:"flow.command-result/v1",command:"ffmpeg-plan",outcome:"complete",exit_code:0,
    diagnostics:[],result:{schema_version:"flow.ffmpeg-plan/v1",source:query.source,contract,
      media_inspected:false,execution_authorized:false,steps:[step]}};
  const report = {schema:"renderflow.hevc-candidate-check/v1",preset,published:false,frames:60,streams:2,
    source_sha256:sha,candidate_sha256:"b".repeat(64),argv_sha256:"c".repeat(64),
    source:step.input, output:null, ...toolPins,
    checks:["container","faststart","hevc_hvc1","packet_timing","copied_streams","decode"],
    ffmpeg:"ffmpeg synthetic",ffprobe:"ffprobe synthetic",
    decoded_pixel_format:route === "macos-nv12" ? "yuv420p" : "yuv420p10le"};
  return {query, plan, report};
}

test("independent presets bind the same selected input with or without AAC", () => {
  for (const route of ["software","macos-p010le","macos-nv12"]) {
    const {query, plan, report} = scenario(route);
    const preset = resolvePlan(plan, query);
    assert.deepEqual(preset, report.preset);
    for (const path of [audio,silent]) {
      const source = fixture(pack(path), path, sha, 321);
      report.streams = path === audio ? 2 : 1;
      assert.equal(candidate(report, preset, source, query.source, toolPins).published, false);
    }
  }
});

test("refuse stale inputs and reordered or executable plans", () => {
  assert.throws(() => fixture(pack(audio), silent, sha, 321));
  assert.throws(() => fixture(pack(audio), audio, "b".repeat(64), 321));
  assert.throws(() => fixture(pack(audio), audio, sha, 320));
  assert.throws(() => request("automatic", "/a", "/b"));
  for (const corrupt of [
    p => p.outcome = "partial",
    p => p.result.contract.fallback = "software",
    p => p.result.contract.output.audio = "drop",
    p => p.result.contract.provider_binding = "some-tool",
    p => p.result.execution_authorized = true,
    p => p.result.steps.push(p.result.steps[0]),
    p => p.result.steps[0].input = "/other.mp4",
    p => p.result.steps[0].output = "/wrong.mp4",
    p => p.result.steps[0].depends_on = 0,
    p => p.result.steps[0].preset.arguments = ["-y"],
    p => p.result.steps[0].preset.crf = 16,
    p => p.result.steps[0].settings.quality = 65,
  ]) {
    const {plan, query} = scenario("software");
    corrupt(plan);
    assert.throws(() => resolvePlan(plan, query));
  }
});

test("a successful process cannot substitute a different encode or publish a file", () => {
  for (const [key, value] of Object.entries({published:true, frames:59, streams:1,
    output:"/wrong.mp4", source:"/wrong.mp4", checks:[], ffmpeg_sha256:sha, ffprobe_sha256:sha,
    decoded_pixel_format:"yuv420p", source_sha256:"e".repeat(64), candidate_sha256:sha,
    argv_sha256:"invalid", ffmpeg:"", preset:{id:"other"}, schema:"future"})) {
    const {plan, query, report} = scenario("macos-p010le");
    const selected = resolvePlan(plan, query);
    const source = fixture(pack(audio), audio, sha, 321);
    assert.throws(() => candidate({...report, [key]:value}, selected, source, query.source, toolPins));
  }
});

test("reject duplicate keys including escape-equivalent keys", () => {
  assert.throws(() => document('{"a":1,"\\u0061":2}'));
  assert.throws(() => document("[".repeat(33) + "]".repeat(33)));
  assert.equal(document('{"a":[{"a":"}"}]}').a[0].a, "}");
});

test("synthetic export accepts only the reviewed job, tool pins and retained output", () => {
  for (const route of ["software","macos-nv12","macos-p010le"]) {
    const {plan, report} = scenario(route);
    const step = plan.result.steps[0];
    const identities = {source_sha256:sha,provider_sha256:"d".repeat(64),
      ffmpeg_sha256:"e".repeat(64),ffprobe_sha256:"f".repeat(64)};
    const expected = {...identities,provider:"/bin/renderflow",directory:"/bin",request:"0".repeat(64)};
    const job = {schema_version:"flow.hevc-job/v1",destination:"new_file_only",
      execution:"trusted_unconfined_local_candidate",step,provider:expected.provider,
      tools_directory:expected.directory,request_sha256:expected.request,identities};
    const envelope = {...plan,command:"ffmpeg-export",result:{schema_version:"flow.hevc-preview/v1",
      approval_sha256:"7".repeat(64),executed:false,job}};
    const preview = checkPreview(envelope, step, expected);
    for (const field of Object.keys(expected)) {
      assert.throws(() => checkPreview(envelope, step, {...expected,[field]:"other"}));
    }
    const receipt = {...report,schema:"renderflow.hevc-export/v1",published:true,source:step.input,
      output:step.output,ffmpeg_sha256:identities.ffmpeg_sha256,ffprobe_sha256:identities.ffprobe_sha256,
      checks:["container","faststart","hevc_hvc1","packet_timing","copied_streams","decode"]};
    const result = {...preview,schema_version:"flow.hevc-result/v1",executed:true,
      output_sha256:receipt.candidate_sha256,receipt};
    const observe = (overrides, retained = result.output_sha256) =>
      checkExport({...envelope,result:{...result,...overrides}}, preview, report, retained);
    assert.equal(observe({}).published, true);
    assert.throws(() => observe({}, "1".repeat(64)));
    for (const change of [{approval_sha256:"a".repeat(64)}, {executed:false}, {job:{}},
      {receipt:{...receipt,checks:[]}}, {receipt:{...receipt,ffprobe_sha256:sha}},
      {receipt:{...receipt,output:step.input}}, {receipt:{...receipt,published:false}}]) {
      assert.throws(() => observe(change));
    }
  }
});

function trial(route) {
  const {plan, query, report} = scenario(route);
  const step = plan.result.steps[0];
  step.receipt_version = query.steps[0].receipt_version = 2;
  resolvePlan(plan, query);
  const host = route === "software" ? "linux" : "macos";
  const identities = {provider_sha256:"d".repeat(64),ffmpeg_sha256:"e".repeat(64),ffprobe_sha256:"f".repeat(64)};
  const expected = {...identities,provider:"/bin/renderflow",directory:"/bin",request:"0".repeat(64)};
  const job = {schema_version:"flow.hevc-probe-job/v1",step_index:0,preset:step.preset,settings:step.settings,
    execution:"trusted_unconfined_local_candidate",sample:"two_generated_frames_320x240",
    fallback:"none",media_access_requested:false,output_requested:false,provider:expected.provider,
    tools_directory:expected.directory,request_sha256:expected.request,identities};
  const preview = {...plan,command:"ffmpeg-probe",result:{schema_version:"flow.hevc-probe-preview/v1",
    approval_sha256:"7".repeat(64),executed:false,export_authorized:false,job}};
  const evidence = {schema:"renderflow.hevc-readiness/v1",preset:step.preset,host_os:host,host_arch:"aarch64",
    status:"ready",reason:null,encoder:step.settings.encoder,input_pixel_format:step.settings.pixel_format,
    fallback:"none",release_qualified:false,published:false,toolchain:{ffmpeg:report.ffmpeg,ffprobe:report.ffprobe,
      ffmpeg_sha256:identities.ffmpeg_sha256,ffprobe_sha256:identities.ffprobe_sha256},
    sample:{frames:2,width:320,height:240,decoded_pixel_format:report.decoded_pixel_format,
      candidate_sha256:"3".repeat(64)}};
  const outcome = {...preview,result:{...preview.result,job:structuredClone(job),
    schema_version:"flow.hevc-probe-result/v1",executed:true,status:"ready",release_qualified:false,report:evidence}};
  const exercise = () => checkProbe(outcome, checkProbePreview(preview, step, expected), host);
  return {query,plan,step,report,expected,preview,outcome,evidence,exercise};
}

test("check distinct software and Mac controls including explicit overrides", () => {
  for (const [route, key, value] of [["software","crf",0],["macos-nv12","quality",99]]) {
    const {query, plan, step} = trial(route);
    query.steps[0].preset[key] = step.settings[key] = step.preset[key] = value;
    assert.equal(resolvePlan(plan, query)[key], value);
    delete step.receipt_version;
    assert.throws(() => resolvePlan(plan, query));
  }
});

test("probe preview, host and two decoded frames are bound to one route", () => {
  for (const route of ["software","macos-nv12","macos-p010le"]) {
    assert.equal(trial(route).exercise().status, "ready");
    for (const corrupt of [
      t => t.preview.result.job.media_access_requested = true,
      t => t.preview.result.job.output_requested = true,
      t => t.expected.provider_sha256 = sha,
      t => t.outcome.result.approval_sha256 = sha,
      t => t.outcome.result.export_authorized = true,
      t => t.outcome.result.job.step_index = 1,
      t => t.evidence.release_qualified = true,
      t => t.evidence.toolchain.ffmpeg_sha256 = sha,
      t => t.evidence.host_os = "other",
      t => t.evidence.sample.frames = 1,
      t => t.evidence.sample.decoded_pixel_format = "unknown",
      t => t.evidence.fallback = "software",
    ]) {
      const t = trial(route);
      corrupt(t);
      assert.throws(t.exercise);
    }
  }
});

test("unavailable is explicit and carries no success sample", () => {
  const {outcome,preview,evidence,exercise} = trial("macos-p010le");
  outcome.outcome = outcome.result.status = evidence.status = "unavailable";
  outcome.exit_code = 4;
  evidence.reason = "initialization_failed";
  assert.throws(exercise);
  evidence.sample = null;
  assert.equal(exercise().reason, "initialization_failed");
  evidence.host_os = "linux";
  evidence.reason = "unsupported_host";
  evidence.toolchain = null;
  assert.equal(checkProbe(outcome, preview.result, "linux").reason, "unsupported_host");
  outcome.exit_code = 0;
  assert.throws(() => checkProbe(outcome, preview.result, "linux"));
});

test("measured exports preserve the pinned probe and quick pack stream inventory", () => {
  for (const route of ["software","macos-nv12","macos-p010le"]) for (const path of [silent,audio]) {
    const {step,report,exercise,plan,expected} = trial(route), probe = exercise();
    const observed = fixture(pack(path), path, sha, 321);
    const preview = {approval_sha256:"4".repeat(64),job:{step,identities:expected}};
    const tracks = [{source_codec:"h264",output_codec:"hevc",packets:60,max_pts_delta_us:0,max_duration_delta_us:0}];
    if (path === audio) tracks.push({source_codec:"aac",output_codec:"aac",packets:95,max_pts_delta_us:0,max_duration_delta_us:0});
    const receipt = {...report,...probe.toolchain,streams:observed.streams,schema:"renderflow.hevc-export/v2",
      published:true,source:step.input,output:step.output,encoder:probe.encoder,input_pixel_format:probe.input_pixel_format,
      host_os:probe.host_os,host_arch:probe.host_arch,fallback:"none",release_qualified:false,
      checks:["container","faststart","hevc_hvc1","packet_timing","copied_streams","decode"],
      measurements:{width:128,height:72,source_pixel_format:"yuv420p",sample_aspect_ratio:"1:1",
        field_order:"progressive",color_range:"tv",color_space:"bt709",color_transfer:"bt709",
        color_primaries:"bt709",source_duration_us:2000000,output_duration_us:2001000,preserved_tags:0,tracks}};
    const check = r => checkExport({...plan,command:"ffmpeg-export",result:{...preview,
      schema_version:"flow.hevc-result/v1",executed:true,output_sha256:report.candidate_sha256,receipt:r}},
      preview, observed, report.candidate_sha256, probe);
    assert.equal(check(receipt).measurements.tracks.length, observed.streams);
    for (const corrupt of [
      r => r.schema = "renderflow.hevc-export/v1", r => r.encoder = "other", r => r.host_arch = "other",
      r => r.ffmpeg = "changed", r => r.release_qualified = true, r => r.fallback = "software",
      r => r.measurements.width = 126, r => r.measurements.source_duration_us = 2001001,
      r => r.measurements.output_duration_us++, r => r.measurements.color_transfer = "smpte2084",
      r => r.measurements.tracks.pop(), r => r.measurements.tracks[0].packets--,
      r => r.measurements.tracks.at(-1).output_codec = "mp3",
      r => r.measurements.tracks[0].max_pts_delta_us = 1001,
      r => r.measurements.tracks.at(-1).max_duration_delta_us = -1,
    ]) {
      const altered = structuredClone(receipt);
      corrupt(altered);
      assert.throws(() => check(altered));
    }
  }
});

test("generation and encoding bind both media tool digests", () => {
  const manifest = {tools:{ffmpeg:{sha256:toolPins.ffmpeg_sha256},ffprobe:{sha256:toolPins.ffprobe_sha256}}};
  assert.deepEqual(checkPackTools(manifest, toolPins), toolPins);
  assert.deepEqual(checkPackTools(manifest), toolPins);
  assert.throws(() => checkPackTools({}));
  for (const tool of ["ffmpeg","ffprobe"]) {
    const changed = structuredClone(manifest);
    changed.tools[tool].sha256 = sha;
    assert.throws(() => checkPackTools(changed, toolPins));
    changed.tools[tool].sha256 = "incomplete";
    assert.throws(() => checkPackTools(changed));
  }
});

test("rehearsal controls stay explicit, bounded and encoder-specific", () => {
  assert.deepEqual(selectedControl("software", {}), {});
  for (const value of [0, 22, 51]) {
    assert.deepEqual(selectedControl("software", {crf:String(value)}), {crf:value});
  }
  for (const route of ["macos-nv12","macos-p010le"]) {
    for (const value of [1, 65, 100]) {
      assert.deepEqual(selectedControl(route, {quality:String(value)}), {quality:value});
    }
    for (const bad of [{crf:"1"},{quality:"0"},{quality:"101"},{quality:"65",crf:"22"}]) {
      assert.throws(() => selectedControl(route, bad));
    }
  }
  assert.throws(() => selectedControl("software", {quality:"65"}));
  for (const crf of ["52","-1","1.5","22 -y","00","1e1","",null]) {
    assert.throws(() => selectedControl("software", {crf}));
  }
});

test("record measured size increases honestly and keep elapsed time bounded", () => {
  assert.deepEqual(exportMetrics(200, 310, 123.6),
    {source_bytes:200,output_bytes:310,bytes_saved:-110,export_elapsed_ms:124});
  assert.equal(exportMetrics(400, 220, 0).bytes_saved, 180);
  for (const bad of [[0,1,1],[1,-1,1],[1,9*1024*1024,1],[1,1,-1],[1,1,Infinity]]) {
    assert.throws(() => exportMetrics(...bad));
  }
});

test("bind the candidate receipt to one selected build and checked preset", () => {
  const pins = {flow:sha, renderflow:"b".repeat(64), "optiflow-bench":"c".repeat(64)};
  for (const route of ["software","macos-nv12","macos-p010le"]) {
    const control = route === "software" ? {crf:23} : {quality:72};
    const preset = {...request(route,"in","out").steps[0].preset, ...control};
    const ready = {schema_version:"flow.hevc-export-rehearsal/v2", status:"complete",
      preset, manifest_sha256:sha, program_sha256:pins, inputs_unchanged:true, uploaded:false,
      release_qualified:false, probe_approval_refused_for_export:true, temporary_exports:2,
      probe:{report:{preset,status:"ready",fallback:"none"},provider_sha256:pins.renderflow},
      cases:[audio,silent].map(fixture => ({fixture,stale_approval_refused:true,existing_output_preserved:true}))};
    const check = (report,exit = 0) => checkRehearsal(report,exit,route,control,pins);
    assert.equal(check(ready),ready);
    for (const mutate of [
      x => x.program_sha256.flow = "d".repeat(64),
      x => x.program_sha256["optiflow-bench"] = "e".repeat(64),
      x => x.probe.provider_sha256 = "f".repeat(64),
      x => x.preset.version++,
      x => x.probe.report.fallback = "software",
      x => x.release_qualified = true,
      x => x.uploaded = true,
      x => x.cases.reverse(),
      x => x.cases[1].existing_output_preserved = false,
      x => x.probe_approval_refused_for_export = false,
      x => x.inputs_unchanged = false,
    ]) {
      const changed = structuredClone(ready);
      mutate(changed);
      assert.throws(() => check(changed));
    }
    const unavailable = structuredClone(ready);
    Object.assign(unavailable, {status:"unavailable",temporary_exports:0,cases:[]});
    delete unavailable.probe_approval_refused_for_export;
    Object.assign(unavailable.probe.report,{status:"unavailable",reason:"initialization_failed"});
    assert.equal(check(unavailable,4),unavailable);
    assert.throws(() => check(unavailable));
    assert.throws(() => check(ready,4));
    assert.throws(() => check({...unavailable,temporary_exports:1},4));
    unavailable.probe.report.reason = "";
    assert.throws(() => check(unavailable,4));
  }
});
