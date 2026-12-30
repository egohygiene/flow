// Expectations for the checked-in examples. Keep these independent of CLI output.
import {requireCheck} from "./hevc_contract.mjs";

const video = "clean_master", words = "lyrics_bundle", audio = "audio_bundle", logo = "variant:logo";
const all = [video, words, audio, logo];
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

export function studioCases(preset, work) {
  requireCheck(preset.schema_version === "flow.studio-preset/v1" && preset.installation === null &&
    preset.source.kind === "import" && preset.finishes.length === 1 &&
    preset.finishes[0].variants[0].id === "logo" && preset.finishes[0].variants[0].role === "watermarked" &&
    work.schema_version === "flow.studio-work/v1" && same(work.variants, ["logo"]) &&
    [work.video, work.audio, work.manual_srt].every(path => path.startsWith("/synthetic/")),
    "Use the synthetic studio example only");
  const scenario = (name, fields, outputs, command = "project-cascade") => ({
    name, command, work: {...work, ...fields}, outputs,
    status: command !== "project-cascade" ? 4 : outputs === null ? 3 : 0,
  });
  const noVideo = {video: null, variants: []};
  return [
    scenario("full", {}, all),
    scenario("without audio", {audio: null}, [video, words, logo]),
    scenario("without lyrics", {manual_srt: null}, [video, audio, logo]),
    scenario("without branding", {variants: []}, [video, words, audio]),
    scenario("only video", {audio: null, manual_srt: null, variants: []}, [video]),
    scenario("only audio", {...noVideo, manual_srt: null}, [audio]),
    scenario("only lyrics", {...noVideo, audio: null}, [words]),
    scenario("audio and lyrics", noVideo, [words, audio]),
    scenario("different handoff", {destinations: ["tiktok"]}, all),
    scenario("no input", {...noVideo, audio: null, manual_srt: null}, null),
    scenario("orphan variant", {video: null}, null),
    scenario("repeat variant", {variants: ["logo", "logo"]}, null),
    scenario("unknown variant", {variants: ["unknown"]}, null),
    scenario("untimed lyrics", {manual_srt: "/synthetic/words.txt"}, null),
    scenario("unrequested action", {upload: true}, null),
    scenario("overlap", {workspace: "/synthetic"}, null),
    scenario("missing installation", {}, null, "studio-plan"),
    scenario("missing installation catalog", {}, null, "studio-catalog"),
  ];
}

export function checkStudio(test, status, envelope, presetDigest, workDigest) {
  const check = (ok, detail) => requireCheck(ok, test.name + " failed " + detail);
  check(status === test.status && envelope.schema_version === "flow.command-result/v1" &&
    envelope.command === test.command && envelope.exit_code === status, "command identity or exit");
  if (test.outputs === null) {
    check(envelope.result === null && envelope.outcome === (status === 4 ? "unavailable" : "refused") &&
      envelope.diagnostics?.length === 1 &&
      envelope.diagnostics[0].code === (status === 4 ? "unavailable" : "invalid_input"), "refusal");
    return;
  }
  const r = envelope.result;
  check(envelope.outcome === "complete" && same(envelope.diagnostics, []) &&
    r?.schema_version === "flow.studio-cascade/v1" && r.preset_file_sha256 === presetDigest &&
    r.selection_file_sha256 === workDigest && r.installation_selected === false, "document binding");
  for (const field of ["media_inspected", "provider_invoked", "publication_authorized", "approval_created"]) {
    check(r[field] === false, field);
  }
  check(!JSON.stringify(r).includes("/synthetic/") && !JSON.stringify(r).includes(test.work.workspace),
    "source paths in projection");
  check(same(r.requested_destinations, test.work.destinations ?? ["archive"]), "destination selection");
  check(same(r.required_artifacts, test.outputs) && Array.isArray(r.steps) &&
    same(r.steps.map(s => s.id), test.outputs), "output membership or order");
  for (const s of r.steps) {
    check(s.required === true && same(s.depends_on, s.id === logo ? [video] : []) &&
      s.owner === ([words, audio].includes(s.id) ? "renderflow" : "aniflow"), "dependency or owner");
    if (s.id === logo) check(s.role === "watermarked" && s.inputs.includes("creator_image"), "branding");
    if (s.id === words) check(s.inputs.includes("manual_srt"), "manual timing");
    if (s.id === video) check(s.source_profile === "source-video-import-v1", "source route");
  }
}
