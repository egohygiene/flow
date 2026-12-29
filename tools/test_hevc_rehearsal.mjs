import assert from "node:assert/strict";
import test from "node:test";
import {candidate, document, fixture, request, resolvePlan} from "./hevc_contract.mjs";

const audio = "inputs/landscape-motion.mp4", silent = "negatives/video-only.mp4";
const sha = "a".repeat(64);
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
      assert.equal(candidate(report, preset, source).published, false);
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
    decoded_pixel_format:"yuv420p", source_sha256:"e".repeat(64), candidate_sha256:sha,
    argv_sha256:"invalid", ffmpeg:"", preset:{id:"other"}, schema:"future"})) {
    const {plan, query, report} = scenario("macos-p010le");
    const selected = resolvePlan(plan, query);
    const source = fixture(pack(audio), audio, sha, 321);
    assert.throws(() => candidate({...report, [key]:value}, selected, source));
  }
});

test("reject duplicate keys including escape-equivalent keys", () => {
  assert.throws(() => document('{"a":1,"\\u0061":2}'));
  assert.throws(() => document("[".repeat(33) + "]".repeat(33)));
  assert.equal(document('{"a":[{"a":"}"}]}').a[0].a, "}");
});
