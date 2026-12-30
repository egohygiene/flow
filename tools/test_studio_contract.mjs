// Unit checks for the rehearsal itself. These responses are synthetic.
import {readFileSync} from "node:fs";
import {document, requireCheck} from "./hevc_contract.mjs";
import {checkReport, reportFixture} from "./studio_report_contract.mjs";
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

const fixture = reportFixture(workHash, 42);
function response() {
  return {
    command: "studio-report", schema_version: "flow.command-result/v1", outcome: "partial",
    exit_code: 9, diagnostics: [], result: {
      schema_version: "flow.studio-report/v1", state: "manual_review_required",
      package_manifest_sha256: presetHash, catalog_sha256: fixture.catalog_sha256,
      copied_bytes_verified: true, file_count: 1, total_bytes: 42, action_count: 4,
      publication_authorized: false, current_qc_performed: false, provider_invoked: false,
      platform_compliance_verified: false, release_qualified: false,
      actions: [{kind: "supply_metadata"}, {kind: "review"}],
      destinations: [
        {destination: "archive", primary_assigned: true,
          files: [{id: "preserve", sha256: workHash, relative: "archive/001-master.mp4"}],
          actions: [{kind: "select_audio_policy"}]},
        {destination: "tiktok", primary_assigned: false, files: [],
          actions: [{kind: "select_destination_payload"}]},
      ],
    },
  };
}
const inspect = value => checkReport(9, value, presetHash, fixture, "/private/example");
inspect(response());
const mutations = [
  r => r.release_qualified = true,
  r => r.upload_path = "/private/example/video.mp4",
  r => r.current_qc_performed = true,
  r => r.publication_authorized = true,
  r => r.platform_compliance_verified = true,
  r => r.provider_invoked = true,
  r => r.package_manifest_sha256 = workHash,
  r => r.destinations[0].files[0].sha256 = presetHash,
  r => r.destinations[1].primary_assigned = true,
  r => r.actions.pop(),
  r => r.action_count = 0,
];
for (const change of mutations) {
  const sample = response();
  change(sample.result);
  let rejected = false;
  try { inspect(sample); } catch { rejected = true; }
  requireCheck(rejected, "Incorrect Studio report escaped the response checks");
}
console.log("Synthetic Studio report and " + mutations.length + " mutations checked");
