#!/usr/bin/env python3
"""Explicit synthetic source-contract checks with already-built Flow and Aniflow.

No real media, inference, real FFmpeg probe, model download, brew or publication.
Only synthetic version-banner shims may execute during dependency preparation.
Every fixture file is created below one fresh private directory. Real executables
are supplied explicitly; their source revisions are operator declarations.
This file is authored for a later authorized session and has not been run here.
"""
from __future__ import annotations
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import selectors
import shutil
import signal
import subprocess
import time

MAX_STDOUT = 33554432
MAX_STDERR = 1048576
DEADLINE = 120

def require(condition, message):
    if not condition:
        raise ValueError(message)

def digest(data):
    return hashlib.sha256(data).hexdigest()

def unique(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, "duplicate capture key")
        result[key] = value
    return result

def document(data):
    return json.loads(data, object_pairs_hook=unique)

def encode(value):
    return (json.dumps(value, sort_keys=True, indent=2, ensure_ascii=False) + "\n").encode()

def put(path, data, mode=0o600):
    with path.open("xb") as writer:
        writer.write(data)
        writer.flush()
        os.fsync(writer.fileno())
    path.chmod(mode)

def pin(path):
    data = path.read_bytes()
    return {"path": native(path), "sha256": digest(data), "byte_count": len(data)}

def native(path):
    return {"encoding": "utf8", "value": str(path)}

def stop(process):
    try:
        os.killpg(process.pid, signal.SIGTERM)
    except ProcessLookupError:
        pass
    try:
        process.wait(timeout=5)
    except subprocess.TimeoutExpired:
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        process.wait(timeout=5)

class Session:
    def __init__(self, root):
        self.root, self.records = root, []
        (root / "captures").mkdir(mode=0o700)

    def invoke(self, label, argv, expect=0):
        require(re.fullmatch(r"[a-z0-9-]+", label), "fixed control label required")
        started = time.monotonic()
        process = subprocess.Popen([str(value) for value in argv], cwd=self.root,
                                   env={"PATH": os.defpath}, stdin=subprocess.DEVNULL,
                                   stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                   start_new_session=True)
        selector = selectors.DefaultSelector()
        buffers = {"stdout": bytearray(), "stderr": bytearray()}
        selector.register(process.stdout, selectors.EVENT_READ, "stdout")
        selector.register(process.stderr, selectors.EVENT_READ, "stderr")
        problem = None
        try:
            while selector.get_map():
                require(time.monotonic() - started < DEADLINE, "control deadline exceeded")
                for selected, _ in selector.select(timeout=0.25):
                    part = os.read(selected.fileobj.fileno(), 65536)
                    if not part:
                        selector.unregister(selected.fileobj)
                        selected.fileobj.close()
                        continue
                    captured = buffers[selected.data]
                    maximum = MAX_STDOUT if selected.data == "stdout" else MAX_STDERR
                    require(len(captured) + len(part) <= maximum, "bounded capture exceeded")
                    captured.extend(part)
            process.wait(timeout=max(0.1, DEADLINE - (time.monotonic() - started)))
        except Exception as error:
            problem = error
            stop(process)
        finally:
            selector.close()
            for stream in [process.stdout, process.stderr]:
                if stream and not stream.closed:
                    stream.close()
        for stream, data in buffers.items():
            put(self.root / "captures" / (label + "." + stream), bytes(data))
        record = {"id": label, "argv": [str(v) for v in argv], "code": process.returncode,
                  "stdout_sha256": digest(buffers["stdout"]), "stderr_sha256": digest(buffers["stderr"]),
                  "scope": "synthetic source contract; not native/media/release qualification"}
        self.records.append(record)
        put(self.root / "captures" / (label + ".json"), encode(record))
        if problem:
            raise problem
        if expect == "refused":
            require(process.returncode in {2, 3, 4, 5, 6, 7, 8}, "expected an explicit noncancelled refusal")
        else:
            require(process.returncode == expect, "unexpected command outcome: " + label)
        value = document(bytes(buffers["stdout"]))
        require(isinstance(value, dict), "one structured result required")
        return value

def capture_descriptor(session, executable, tool):
    argv = [executable, "release-contract", "--format", "json"] if tool == "flow" else [executable, "--output", "json", "release-contract"]
    envelope = session.invoke(tool + "-descriptor", argv)
    if tool == "flow":
        require(envelope["schema_version"] == "flow.command-result/v1" and envelope["outcome"] == "complete", "Flow envelope differs")
    else:
        require(envelope["schema_version"] == 1 and envelope["status"] == "success", "Aniflow envelope differs")
    value = envelope["result"]
    require(value["tool"] == tool and value["qualification"] == "not_established_by_contract_description", "candidate descriptor differs")
    return value

def run(args):
    require(os.name == "posix", "this control harness supports native Mac/Linux source candidates only")
    require(all(re.fullmatch(r"[0-9a-f]{40}", value) for value in [args.flow_source_revision, args.aniflow_source_revision]),
            "full operator-declared source revisions required")
    root = args.work_directory.absolute()
    require(root.parent.resolve() == root.parent and root.parent.is_dir(), "canonical existing work parent required")
    root.mkdir(mode=0o700)  # never adopt or clean an existing directory
    session = Session(root)
    binaries = root / "candidate-binaries"
    binaries.mkdir(mode=0o700)
    for tool, source in [("flow", args.flow), ("aniflow", args.aniflow)]:
        source = source.resolve(strict=True)
        require(source.is_file() and source.stat().st_size <= 536870912, "bounded explicit source candidate executable required")
        shutil.copyfile(source, binaries / tool)
        (binaries / tool).chmod(0o700)
    flow, ani = binaries / "flow", binaries / "aniflow"
    flow_descriptor = capture_descriptor(session, flow, "flow")
    ani_descriptor = capture_descriptor(session, ani, "aniflow")
    for tool, value in [("flow", flow_descriptor), ("aniflow", ani_descriptor)]:
        put(root / (tool + "-descriptor.json"), encode(value))
    require(args.target in ani_descriptor["native_packaging_targets"], "selected target outside Aniflow source contract")
    effects = ["read_originals", "write_new_outputs", "direct_provider", "trusted_unconfined"]
    artifact = {"version": ani_descriptor["version"], "source_revision": args.aniflow_source_revision, "name": "aniflow",
                "sha256": pin(ani)["sha256"], "byte_count": pin(ani)["byte_count"],
                "release_url": "https://github.com/egohygiene/aniflow/synthetic-fixture-not-a-published-release"}
    contract = {"identifier": "aniflow.release-contract/v1", "sha256": pin(root / "aniflow-descriptor.json")["sha256"]}
    rows = []
    for identifier, profile, selected_effects in [
        ("synthetic-source", "music-video-source-v1", effects),
        ("synthetic-preparation", "managed-source-preparation-v1", effects + ["write_managed_cache", "retain_managed_packages"])]:
        rows.append({"id": identifier, "tool": "aniflow", "interface": "flow_route", "target": args.target, "profile": profile,
                     "input": "synthetic bytes; deliberately not valid media", "output": "source contract control only",
                     "effects": selected_effects, "implementation": "implemented", "artifact": artifact, "contracts": [contract],
                     "requirements": [], "owner_issue": "https://github.com/egohygiene/aniflow/issues/299",
                     "next_action": "fixture declaration only; no publication or native evidence"})
    cohort = {"schema_version": "flow.release-cohort/v1", "id": "synthetic-upscale-source-controls",
              "flow_version": flow_descriptor["version"], "targets": [args.target], "retained_rows": [r["id"] for r in rows], "rows": rows}
    put(root / "cohort.json", encode(cohort))
    request = {"schema_version": "flow.suite-install-request/v1", "cohort": pin(root / "cohort.json"),
               "target": args.target, "install_directory": native(root / "installed"),
               "tools": [{"tool": "aniflow", "row_id": "synthetic-source", "executable": pin(ani),
                          "contracts": [{"identifier": contract["identifier"], "file": pin(root / "aniflow-descriptor.json")}], "extras": []}],
               "timeout_ms": 120000, "maximum_total_bytes": 2147483648}
    put(root / "suite.json", encode(request))
    installed = session.invoke("candidate-copy", [flow, "suite-install", "--request", root / "suite.json",
        "--acknowledge-unqualified-candidate", "--format", "json"])["result"]
    require(installed["receipt"]["native_qualified"] is False, "candidate copy cannot qualify native behavior")
    # The installer reports the exact receipt digest; it is never guessed from existence.
    installation_sha = installed["receipt_sha256"]
    manual = root / "manual-models"
    manual.mkdir(mode=0o700)
    for name in ["ffmpeg", "ffprobe"]:
        # Only the exact early prerequisite protocol is admitted. Any source,
        # filter, decode or encode invocation fails; these are not FFmpeg.
        script = ("#!/bin/sh\n"
                  '[ "$#" -eq 1 ] && [ "$1" = -version ] || exit 19\n'
                  f"printf '%s\\n' '{name} version 8.0.1'\n")
        put(manual / name, script.encode(), 0o700)
    for name in ["upscayl-bin", "realesr-animevideov3-x4.param", "realesr-animevideov3-x4.bin"]:
        put(manual / name, ("synthetic fixture " + name + "; never executed").encode(),
            0o700 if name == "upscayl-bin" else 0o600)
    source = root / "synthetic source 曲.mp4"
    original = b"synthetic source identity only; not decodable video"
    put(source, original)
    project = {"schema_version": "flow.upscale-project/v1", "project_id": "synthetic-passionate",
               "installation": {"root": native(root / "installed"), "receipt_sha256": installation_sha},
               "video": native(source), "workspace": native(root / "project"),
               "aniflow_configuration": {"schema": "aniflow.managed-music-video/v1", "ffmpeg": str(manual / "ffmpeg"), "ffprobe": str(manual / "ffprobe"),
                   "tools": {"cache_directory": str(root / "unused-managed-cache"), "offline": True, "no_download": True,
                             "upscayl": {"executable": str(manual / "upscayl-bin"), "version": "2.15.0", "model": "realesr-animevideov3",
                                        "model_param": str(manual / "realesr-animevideov3-x4.param"), "model_weights": str(manual / "realesr-animevideov3-x4.bin")}},
                   "output_scale": 2, "interpolation": None},
               "allow_download": False, "tool_directories": [], "rows": {"source": "synthetic-source", "preparation": "synthetic-preparation"},
               "limits": {"timeout_ms": 120000, "max_input_bytes": 1048576, "max_output_bytes": 1048576,
                          "max_total_output_bytes": 2097152, "max_artifacts": 16}}
    put(root / "project.json", encode(project))
    # Export is independent of cohort/tool/media availability and grants no execution authority.
    authoring = document(encode(project))
    authoring["installation"]["root"] = native(root / "missing-installation")
    authoring["video"] = native(root / "missing-source.mp4")
    authoring["aniflow_configuration"]["upscayl_gpu_id"] = 1
    authoring["aniflow_configuration"]["upscayl_tile_size"] = 64
    authoring["aniflow_configuration"]["maximum_source_pixels"] = 16777216
    put(root / "authoring-project.json", encode(authoring))
    exported = session.invoke("owner-export-before-cohort", [flow, "upscale-owner-request",
        "--project", root / "authoring-project.json", "--output", root / "owner-request.json", "--format", "json"])["result"]
    require(exported["provider_invoked"] is False and exported["media_inspected"] is False
            and exported["approvals_generated"] is False, "owner export granted unintended authority")
    owner_bytes = (root / "owner-request.json").read_bytes()
    owner = document(owner_bytes)
    require(owner["configuration"] == authoring["aniflow_configuration"]
            and owner["source_video"] == str(root / "missing-source.mp4")
            and owner["allow_download"] is False, "owner export changed the selection")
    session.invoke("owner-export-no-clobber", [flow, "upscale-owner-request", "--project",
        root / "authoring-project.json", "--output", root / "owner-request.json", "--format", "json"], "refused")
    require((root / "owner-request.json").read_bytes() == owner_bytes, "owner export overwrote retained bytes")
    session.invoke("owner-export-reserved-workspace", [flow, "upscale-owner-request", "--project",
        root / "authoring-project.json", "--output", root / "project/owner-request.json", "--format", "json"], "refused")
    session.invoke("owner-export-protected-original", [flow, "upscale-owner-request", "--project",
        root / "project.json", "--output", source, "--format", "json"], "refused")
    require(source.read_bytes() == original and not (root / "project").exists()
            and not (root / "missing-installation").exists() and not (root / "missing-source.mp4").exists(),
            "owner export mutated protected or unavailable selections")
    # V2 authoring is pure, even when separate temporal tools/cache do not exist.
    temporal = document(encode(authoring))
    temporal["schema_version"] = "flow.upscale-project/v2"
    temporal["aniflow_configuration"]["interpolation"] = {
        "schema": "aniflow.managed-rife/v1",
        "tools": {"cache_directory": str(root / "unavailable-rife-cache"),
                  "rife": {"executable": str(root / "unavailable-rife-tool"),
                           "model_directory": str(root / "unavailable-rife-models")}},
        "host": {"operating_system": "macos", "architecture": "arm64",
                 "total_memory_mib": 16384, "available_memory_mib": 8192},
        "device_id": 0, "preset": "conservative"}
    put(root / "temporal-v2.json", encode(temporal))
    projected = session.invoke("temporal-owner-export", [flow, "upscale-owner-request",
        "--project", root / "temporal-v2.json", "--output", root / "temporal-owner.json", "--format", "json"])["result"]
    require(projected["provider_invoked"] is False and projected["approvals_generated"] is False,
            "temporal authoring granted launch/approval")
    require(document((root / "temporal-owner.json").read_bytes())["configuration"] == temporal["aniflow_configuration"],
            "temporal authoring changed owner settings")
    legacy_temporal = document(encode(temporal))
    legacy_temporal["schema_version"] = "flow.upscale-project/v1"
    put(root / "temporal-v1-refused.json", encode(legacy_temporal))
    session.invoke("temporal-v1-refused", [flow, "upscale-owner-request", "--project",
        root / "temporal-v1-refused.json", "--output", root / "forbidden-v1-owner.json", "--format", "json"], "refused")
    protected_temporal = document(encode(temporal))
    protected_temporal["workspace"] = native(root / "unavailable-rife-cache" / "run")
    put(root / "temporal-overlap.json", encode(protected_temporal))
    session.invoke("temporal-cache-overlap-refused", [flow, "upscale-owner-request", "--project",
        root / "temporal-overlap.json", "--output", root / "forbidden-overlap-owner.json", "--format", "json"], "refused")
    require(not (root / "unavailable-rife-cache").exists() and not (root / "unavailable-rife-tool").exists()
            and not (root / "unavailable-rife-models").exists() and not (root / "forbidden-v1-owner.json").exists()
            and not (root / "forbidden-overlap-owner.json").exists(), "pure temporal authoring wrote protected inputs")
    # Read-only preflight may execute only the selected owner/tool observations.
    # These shims refuse every media scan, so a refused partial packet is expected.
    session.invoke("preflight-missing-ack", [flow, "upscale-preflight", "--project", root / "project.json",
        "--output-directory", root / "unacknowledged-preflight", "--format", "json"], "refused")
    require(not (root / "unacknowledged-preflight").exists(), "preflight wrote before read-effect acknowledgement")
    refused = session.invoke("preflight-refuses-nonmedia", [flow, "upscale-preflight", "--project", root / "project.json",
        "--output-directory", root / "refused-preflight", "--acknowledge-trusted-unconfined", "--format", "json"], "refused")
    if isinstance(refused.get("result"), dict) and refused["result"].get("schema_version") == "flow.upscale-preflight/v1":
        negative = refused["result"]
        require(negative["state"] in {"blocked", "unavailable"} and negative["ready_to_process"] is False
                and negative["native_qualified"] is False and negative["media_processing_performed"] is False,
                "negative owner observations became media readiness")
    else:
        require(not (root / "refused-preflight/preflight.json").exists(), "operationally failed scan wrote a completed preflight")
    require(source.read_bytes() == original and not (root / "unused-managed-cache").exists()
            and not (root / "project").exists(), "preflight mutated source/cache or reserved media workspace")
    session.invoke("project-preview", [flow, "upscale-preview", "--project", root / "project.json", "--format", "json"])
    configured = session.invoke("project-prepare", [flow, "upscale-prepare", "--project", root / "project.json", "--format", "json"])["result"]
    dependency_plan = Path(configured["preparation_plan"]["value"])
    common = ["--plan", dependency_plan, "--approved-by", "synthetic-control", "--allow-managed-download", "false",
              "--output", root / "dependencies-approval.json", "--format", "json"]
    session.invoke("dependency-approval-missing-ack", [flow, "managed-approve", *common], "refused")
    session.invoke("dependency-approval", [flow, "managed-approve", *common,
        "--acknowledge-trusted-unconfined", "--acknowledge-unqualified-candidate"])
    prepared = session.invoke("dependency-prepare", [flow, "managed-run", "--plan", dependency_plan,
        "--approval", root / "dependencies-approval.json", "--format", "json"])["result"]
    preparation = Path(prepared["artifact"]["directory"]["value"])
    marker = prepared["artifact"]["receipt_sha256"]
    status_args = [flow, "managed-status", "--directory", preparation, "--receipt-sha256", marker, "--format", "json"]
    session.invoke("preparation-current", status_args)
    session.invoke("wrong-flow-marker", [flow, "managed-status", "--directory", preparation, "--receipt-sha256", "0"*64, "--format", "json"], "refused")
    session.invoke("media-plan", [flow, "upscale-plan", "--preparation-directory", preparation,
        "--preparation-sha256", marker, "--output", root / "upscale-plan.json", "--format", "json"])
    session.invoke("media-approval", [flow, "upscale-approve", "--plan", root / "upscale-plan.json", "--approved-by", "synthetic-control",
        "--acknowledge-trusted-unconfined", "--acknowledge-unqualified-candidate", "--output", root / "upscale-approval.json", "--format", "json"])
    session.invoke("dependency-approval-cannot-run-media", [flow, "upscale-run", "--plan", root / "upscale-plan.json",
        "--approval", root / "dependencies-approval.json", "--format", "json"], "refused")
    require(not (root / "project/run").exists(), "wrong approval created a media run")
    for label, selected in [("changed-source", source), ("changed-model", manual / "realesr-animevideov3-x4.param"),
                            ("changed-configuration", preparation / "native/configuration.json")]:
        before = selected.read_bytes()
        selected.write_bytes(b"changed owned synthetic fixture")
        try:
            session.invoke(label, status_args, "refused")
        finally:
            selected.write_bytes(before)
    extra = preparation / "native/extra.json"
    put(extra, b"{}")
    try:
        session.invoke("unexpected-owner-member", status_args, "refused")
    finally:
        extra.unlink()
    duplicate = encode(project).replace(b'"output_scale": 2', b'"output_scale": 2, "output_scale": 4', 1)
    require(duplicate != encode(project), "duplicate fixture was not constructed")
    put(root / "duplicate-project.json", duplicate)
    session.invoke("ambiguous-project", [flow, "upscale-preview", "--project", root / "duplicate-project.json", "--format", "json"], "refused")
    session.invoke("restored-preparation-current", status_args)
    require(not (root / "unused-managed-cache").exists(), "manual no-download preparation wrote a managed cache")
    result = {"schema_version": "flow.upscale-source-controls/v1", "state": "passed", "scope": "synthetic contract checks only",
              "controls": session.records, "operator_declared_source_revisions": {"flow": args.flow_source_revision, "aniflow": args.aniflow_source_revision},
              "executables": {"flow": pin(flow), "aniflow": pin(ani)}, "real_media_used": False,
              "inference_executed": False, "ffmpeg_probed": False, "models_downloaded": False,
              "native_qualified": False, "publication_performed": False}
    put(root / "controls.json", encode(result))
    return {"state": "passed", "controls": len(session.records), "scope": "synthetic source contracts only", "directory": str(root)}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--flow", type=Path, required=True)
    parser.add_argument("--aniflow", type=Path, required=True)
    parser.add_argument("--flow-source-revision", required=True)
    parser.add_argument("--aniflow-source-revision", required=True)
    parser.add_argument("--target", choices=["aarch64-apple-darwin", "x86_64-apple-darwin", "x86_64-unknown-linux-gnu"], required=True)
    parser.add_argument("--work-directory", type=Path, required=True)
    args = parser.parse_args()
    print(json.dumps(run(args), sort_keys=True))

if __name__ == "__main__":
    main()
