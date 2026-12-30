// Unit checks for the rehearsal itself. These responses are synthetic.
import {readFileSync} from "node:fs";
import {document, requireCheck} from "./hevc_contract.mjs";
import {checkStudio, studioCases} from "./studio_contract.mjs";

const read = name => document(readFileSync(new URL("../examples/publishing/" + name + ".json", import.meta.url), "utf8"));
const tests = studioCases(read("studio"), read("work"));
const presetHash = "a".repeat(64), workHash = "b".repeat(64);
const rows = {
  clean_master: {owner: "aniflow", depends_on: [], source_profile: "source-video-import-v1"},
  lyrics_bundle: {owner: "renderflow", depends_on: [], inputs: ["manual_srt", "language"]},
  audio_bundle: {owner: "renderflow", depends_on: []},
  "variant:logo": {owner: "aniflow", depends_on: ["clean_master"], role: "watermarked", inputs: ["creator_image"]},
};

function synthetic(test) {
  const missing = test.status === 4;
  return {
    schema_version: "flow.command-result/v1", command: test.command,
    exit_code: test.status, outcome: missing ? "unavailable" : test.status ? "refused" : "complete",
    diagnostics: test.status ? [{code: missing ? "unavailable" : "invalid_input"}] : [],
    result: !test.outputs ? null : {
      schema_version: "flow.studio-cascade/v1",
      preset_file_sha256: presetHash, selection_file_sha256: workHash,
      installation_selected: false, media_inspected: false, approval_created: false,
      provider_invoked: false, publication_authorized: false,
      requested_destinations: test.work.destinations ?? ["archive"],
      required_artifacts: [...test.outputs],
      steps: test.outputs.map(id => ({id, required: true, ...rows[id]})),
    },
  };
}

requireCheck(tests.length === 18 && tests.filter(t => t.status === 0).length === 9, "Expected 18 rehearsal cases");
for (const test of tests) checkStudio(test, test.status, synthetic(test), presetHash, workHash);
const changes = [
  v => v.command = "run",
  v => v.exit_code = 3,
  v => v.result.preset_file_sha256 = workHash,
  v => v.result.selection_file_sha256 = presetHash,
  v => v.result.requested_destinations = ["tiktok"],
  v => v.result.steps[3].depends_on = [],
  v => v.result.steps[1].owner = "aniflow",
  v => v.result.steps.pop(),
  v => v.result.required_artifacts.shift(),
  v => v.result.publication_authorized = true,
  v => v.result.provider_invoked = true,
  v => v.result.approval_created = true,
  v => v.result.media_inspected = true,
  v => v.result.path = "/synthetic/song.mp4",
  v => v.result.steps[0].source_profile = "other",
  v => v.result.steps[1].inputs = [],
  v => v.result.steps[3].inputs = [],
];
for (const change of changes) {
  const v = synthetic(tests[0]);
  change(v);
  let refused = false;
  try { checkStudio(tests[0], 0, v, presetHash, workHash); } catch { refused = true; }
  requireCheck(refused, "Bad synthetic response escaped rehearsal checks");
}
console.log(tests.length + " synthetic responses and " + changes.length + " mutations checked");
