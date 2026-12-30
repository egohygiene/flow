// Independent expectations for the local synthetic Studio rehearsal.
import {requireCheck} from "./hevc_contract.mjs";

export const syntheticStages = ["clean_master", "lyrics_bundle", "audio_bundle"];
export const isPin = s => typeof s === "string" && /^[0-9a-f]{64}$/.test(s);

export function flowValue(command, status, reply) {
  const partial = command === "studio-report";
  requireCheck(reply?.schema_version === "flow.command-result/v1" && reply.command === command &&
    status === (partial ? 9 : 0) && reply.exit_code === status &&
    reply.outcome === (partial ? "partial" : "complete") && Array.isArray(reply.diagnostics) &&
    !reply.diagnostics.length && reply.result && typeof reply.result === "object",
    "Unexpected outcome from " + command + " (exit " + status + ")");
  return reply.result;
}

// This checks only the topology that the import policy can express.
// Aniflow must still accept the actual bytes, timing and media characteristics.
export function importPolicy(probe) {
  const streams = probe?.streams;
  requireCheck(Array.isArray(streams) && [1, 2].includes(streams.length) &&
    streams[0]?.index === 0 && streams[0].codec_type === "video" && streams[0].disposition?.attached_pic !== 1,
    "Choose a video at stream 0 and at most one audio stream");
  if (streams.length === 1) return "no_audio";
  requireCheck(streams[1].index === 1 && streams[1].codec_type === "audio" && streams[1].codec_name === "aac",
    "Only AAC at stream 1 or a silent video can use this import policy");
  return "aac_stream1";
}

export function checkBranches(guide, states) {
  requireCheck(guide?.schema_version === "flow.studio-guide/v1" && guide.provider_invoked === false &&
    guide.publication_authorized === false && guide.approval_created === false && guide.release_qualified === false &&
    guide.work_id === "synthetic" && guide.stages?.length === 3 && states.length === 3 &&
    guide.progress?.total === 3 && guide.progress.accepted === states.filter(v => v === "accepted").length &&
    guide.progress.needs_attention === 0, "Unexpected Studio selection or progress");
  const branches = {};
  for (const [i, id] of syntheticStages.entries()) {
    const row = guide.stages.find(s => s.id === id);
    requireCheck(row?.state === states[i], "Unexpected stage state for " + id);
    if (row.state !== "planned_only") {
      requireCheck(isPin(row.branch_sha256) && isPin(guide.plan_sha256), "Missing branch binding");
      if (row.state !== "needs_preparation") requireCheck(isPin(row.native_plan_sha256), "Missing native plan");
      if (row.state === "accepted") requireCheck(isPin(row.acceptance_sha256), "Missing acceptance");
    }
    branches[id] = row;
  }
  return branches;
}

export function archiveAssignments(catalog, guide) {
  const stages = checkBranches(guide, syntheticStages.map(() => "accepted"));
  requireCheck(guide.phase === "review_catalog" && catalog?.schema_version === "flow.studio-catalog/v1" &&
    catalog.complete === true && catalog.within_package_limits === true && catalog.publication_authorized === false &&
    catalog.plan_sha256 === guide.plan_sha256 && isPin(catalog.catalog_sha256) &&
    catalog.catalog_sha256 === guide.catalog_sha256 && Array.isArray(catalog.members), "Catalog binding failed");
  const used = new Set(), assignments = [];
  for (const member of catalog.members) {
    const stage = member.stage, a = member.artifact;
    requireCheck(syntheticStages.includes(stage) &&
      member.plan_sha256 === stages[stage].native_plan_sha256 &&
      member.acceptance_sha256 === stages[stage].acceptance_sha256 &&
      typeof a.artifact_id === "string" && a.artifact_id.length && isPin(a.file.sha256) &&
      Number.isSafeInteger(a.file.byte_count) && a.file.byte_count > 0 &&
      a.file.path.encoding === "utf8" && typeof a.file.path.value === "string" &&
      !used.has(JSON.stringify([stage, a.artifact_id])), "Unexpected catalog artifact");
    used.add(JSON.stringify([stage, a.artifact_id]));
    if (stage === "clean_master") {
      requireCheck(a.purpose === "clean_archival_master" && a.artifact_id === "imported_archival_master",
        "Import must yield a clean archival master");
    } else {
      requireCheck(a.purpose === "domain_publication", "Unexpected Renderflow artifact");
      const pattern = stage === "audio_bundle" ? /\.(flac|mp3)$/i : /\.(srt|vtt|lrc|txt|ttml|ass|scc|sbv)$/i;
      if (!pattern.test(a.file.path.value)) continue; // Keep support files private.
    }
    assignments.push({id: "item-" + (assignments.length + 1), stage,
      artifact_id: a.artifact_id, destinations: ["archive"]});
  }
  requireCheck(syntheticStages.every(id => assignments.some(a => a.stage === id)),
    "Expected actual video, audio and timed text deliveries");
  return assignments;
}

export function checkHandoff(verification, report, catalog, manifestHash, assignedCount) {
  requireCheck(isPin(manifestHash) && verification?.schema_version === "flow.studio-verification/v1" &&
    verification.membership_and_bytes_verified === true && verification.manifest_sha256 === manifestHash &&
    verification.catalog_sha256 === catalog.catalog_sha256 && verification.file_count === catalog.members.length &&
    verification.total_bytes === catalog.total_bytes && verification.publication_authorized === false &&
    report?.schema_version === "flow.studio-report/v1" && report.state === "manual_review_required" &&
    report.package_manifest_sha256 === manifestHash && report.catalog_sha256 === catalog.catalog_sha256 &&
    report.copied_bytes_verified === true && report.file_count === verification.file_count &&
    report.total_bytes === verification.total_bytes && report.action_count > 0 &&
    report.destinations?.length === 1 && report.destinations[0].destination === "archive" &&
    report.destinations[0].primary_assigned === true && report.destinations[0].files.length === assignedCount &&
    report.publication_authorized === false && report.release_qualified === false &&
    report.platform_compliance_verified === false && report.current_qc_performed === false,
    "Copied package or manual handoff differs from the reviewed synthetic selection");
}
