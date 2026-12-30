// Tiny, deliberately non-media fixture for the integrity and handoff readers.
import {requireCheck} from "./hevc_contract.mjs";

export function reportFixture(hash, count) {
  return {
    schema_version: "flow.studio-package/v2",
    visibility: "private_review_only",
    catalog_sha256: "a".repeat(64),
    metadata: {work_id: "sample", title: "Example", language: "en"},
    handoff: {
      metadata: {creators: [], description: null, tags: [], destination_fields: []},
      assignments: [{id: "preserve", stage: "clean_master", artifact_id: "clean", destinations: ["archive"]}],
    },
    studio_plan_sha256: "b".repeat(64),
    requested_destinations: ["archive", "tiktok"],
    files: [{
      path: "archive/001-master.mp4", stage: "clean_master", artifact_id: "clean",
      purpose: "clean_archival_master", plan_sha256: "c".repeat(64),
      acceptance_sha256: "d".repeat(64), parent_master_sha256: null,
      byte_count: count, sha256: hash,
    }],
    total_bytes: count, current_qc_performed: false, publication_authorized: false, release_qualified: false,
  };
}

export function checkReport(status, envelope, expected, fixture, privateRoot) {
  const r = envelope.result;
  requireCheck(status === 9 && envelope.command === "studio-report" &&
    envelope.schema_version === "flow.command-result/v1" && envelope.exit_code === status &&
    envelope.outcome === "partial" && envelope.diagnostics?.length === 0 &&
    r?.schema_version === "flow.studio-report/v1" && r.state === "manual_review_required",
    "Expected the partial Studio handoff report");
  requireCheck(r.package_manifest_sha256 === expected && r.catalog_sha256 === fixture.catalog_sha256 &&
    r.copied_bytes_verified === true && r.file_count === 1 && r.total_bytes === fixture.total_bytes &&
    r.destinations?.length === 2 && !JSON.stringify(r).includes(privateRoot), "Incorrect report binding");
  for (const key of ["publication_authorized", "current_qc_performed", "provider_invoked",
    "platform_compliance_verified", "release_qualified"]) requireCheck(r[key] === false, "Unexpected " + key);
  const [archive, video] = r.destinations;
  requireCheck(archive.destination === "archive" && archive.primary_assigned === true &&
    archive.files.length === 1 && archive.files[0].id === "preserve" &&
    archive.files[0].sha256 === fixture.files[0].sha256 && archive.files[0].relative === fixture.files[0].path &&
    archive.actions.some(a => a.kind === "select_audio_policy"), "Missing archival action");
  requireCheck(video.destination === "tiktok" && video.primary_assigned === false && video.files.length === 0 &&
    video.actions.some(a => a.kind === "select_destination_payload") &&
    r.actions.some(a => a.kind === "supply_metadata") && r.actions.some(a => a.kind === "review") &&
    r.action_count === r.actions.length + archive.actions.length + video.actions.length,
    "Missing review or wrong destination coverage");
}
