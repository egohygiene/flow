// CPU-only response tests, independent of local providers and media tools.
import {requireCheck} from "./hevc_contract.mjs";
import {archiveAssignments, checkBranches, checkHandoff, flowValue, importPolicy, syntheticStages} from "./studio_media_contract.mjs";

let rejected = 0;
function refuse(fn) {
  try { fn(); } catch { rejected++; return; }
  throw new Error("Accepted an invalid rehearsal response");
}

const video = {index: 0, codec_type: "video"}, audio = {index: 1, codec_type: "audio", codec_name: "aac"};
requireCheck(importPolicy({streams: [video]}) === "no_audio" &&
  importPolicy({streams: [video, audio]}) === "aac_stream1", "Import policy drift");
for (const streams of [[], [audio], [audio, video], [video, {...audio, codec_name: "opus"}],
  [video, audio, audio], [{...video, disposition: {attached_pic: 1}}]]) refuse(() => importPolicy({streams}));

const envelope = {schema_version: "flow.command-result/v1", command: "studio-report", exit_code: 9,
  outcome: "partial", result: {}, diagnostics: []};
flowValue("studio-report", 9, envelope);
refuse(() => flowValue("studio-report", 0, envelope));
refuse(() => flowValue("studio", 9, envelope));
refuse(() => flowValue("studio-report", 9, {...envelope, diagnostics: [{}]}));

const a = "a".repeat(64), b = "b".repeat(64), c = "c".repeat(64);
const guide = {schema_version: "flow.studio-guide/v1", phase: "review_catalog", work_id: "synthetic",
  provider_invoked: false, publication_authorized: false, approval_created: false, release_qualified: false,
  plan_sha256: b, catalog_sha256: c, progress: {total: 3, accepted: 3, needs_attention: 0},
  stages: syntheticStages.map((id, i) => ({id, state: "accepted", branch_sha256: c,
    native_plan_sha256: a, acceptance_sha256: String(i).repeat(64)}))};
const states = syntheticStages.map(() => "accepted");
checkBranches(guide, states);
refuse(() => checkBranches({...guide, provider_invoked: true}, states));
refuse(() => checkBranches({...guide, stages: guide.stages.map(() => guide.stages[0])}, states));
refuse(() => checkBranches(guide, ["accepted", "accepted", "needs_preparation"]));

const inventory = {schema_version: "flow.studio-catalog/v1", plan_sha256: b, catalog_sha256: c,
  complete: true, within_package_limits: true, publication_authorized: false, total_bytes: 30,
  members: guide.stages.map(({id, acceptance_sha256}, i) => ({stage: id, plan_sha256: a, acceptance_sha256,
    artifact: {artifact_id: i === 0 ? "imported_archival_master" : "delivery",
      purpose: i === 0 ? "clean_archival_master" : "domain_publication", file: {sha256: a, byte_count: 10,
        path: {encoding: "utf8", value: ["/master.mkv", "/cues.vtt", "/audio.flac"][i]}}}}))};
const assignments = archiveAssignments(inventory, guide);
requireCheck(assignments.length === 3 && assignments.every(row => row.destinations.join() === "archive"),
  "Unexpected archive assignment");
for (const mutate of [
  x => { x.complete = false; }, x => { x.catalog_sha256 = b; }, x => { x.members.pop(); },
  x => { x.members[0].acceptance_sha256 = a; }, x => { x.members[0].artifact.purpose = "destination_copy"; },
  x => { x.members[1].artifact.file.path.value = "/support.json"; }, x => { x.members.push(x.members[2]); },
]) {
  const changed = JSON.parse(JSON.stringify(inventory));
  mutate(changed);
  refuse(() => archiveAssignments(changed, guide));
}

const verification = {schema_version: "flow.studio-verification/v1", manifest_sha256: a,
  catalog_sha256: c, file_count: 3, total_bytes: 30, membership_and_bytes_verified: true, publication_authorized: false};
const report = {schema_version: "flow.studio-report/v1", state: "manual_review_required",
  package_manifest_sha256: a, catalog_sha256: c, copied_bytes_verified: true, file_count: 3, total_bytes: 30,
  action_count: 1, destinations: [{destination: "archive", primary_assigned: true, files: assignments}],
  publication_authorized: false, release_qualified: false, platform_compliance_verified: false, current_qc_performed: false};
checkHandoff(verification, report, inventory, a, 3);
for (const change of [{publication_authorized: true}, {release_qualified: true}, {action_count: 0},
  {copied_bytes_verified: false}, {catalog_sha256: a}, {total_bytes: 29}, {destinations: []}]) {
  refuse(() => checkHandoff(verification, {...report, ...change}, inventory, a, 3));
}
console.log("Studio rehearsal response tests passed, including " + rejected + " refusals");
