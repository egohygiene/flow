"""Create reviewable Flow Homebrew archives/formula from exact owned packages.

Run explicitly with python3 -m release.homebrew (PYTHONPATH=scripts).
No download, process, signature, build, installation or publication operation.
"""
from __future__ import annotations
import argparse
import gzip
import io
import json
from pathlib import Path
import re
import tarfile
from . import package as owner

TARGETS = ("aarch64-apple-darwin", "x86_64-apple-darwin", "x86_64-unknown-linux-gnu")
HASH = re.compile(r"[0-9a-f]{64}\Z")
VERSION = re.compile(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\Z")

def archive(files):
    output = io.BytesIO()
    with gzip.GzipFile(fileobj=output, mode="wb", filename="", mtime=0) as compressed:
        with tarfile.open(fileobj=compressed, mode="w", format=tarfile.USTAR_FORMAT) as tar:
            for name, data in sorted(files.items()):
                entry = tarfile.TarInfo(name)
                entry.size, entry.mode, entry.mtime = len(data), 0o755 if name == "bin/flow" else 0o644, 0
                entry.uid = entry.gid = 0
                entry.uname = entry.gname = ""
                tar.addfile(entry, io.BytesIO(data))
    return output.getvalue()

def formula(assets, version, revision):
    owner.require(VERSION.fullmatch(version) is not None and re.fullmatch(r"[0-9a-f]{40}", revision),
                  "exact stable Cargo version/source required")
    owner.require(assets and len(assets) <= 3 and len({a["target"] for a in assets}) == len(assets), "unique selected targets required")
    for item in assets:
        owner.require(item["target"] in TARGETS and item["source_revision"] == revision and
                      item["archive"] == "flow-v" + version + "-" + item["target"] + "-homebrew.tar.gz" and
                      all(HASH.fullmatch(item[k]) for k in ["archive_sha256", "executable_sha256", "descriptor_sha256"]),
                      "exact owned Homebrew archive identity required")
    by_target = {a["target"]: a for a in assets}
    lines = ['require "json"', "", "class Flow < Formula", '  desc "Explicit orchestration for the Ego Hygiene Flow suite"',
             '  homepage "https://github.com/egohygiene/flow"', '  version "' + version + '"', '  license "MIT"', ""]
    def native(item, indent):
        return [indent + 'url "https://github.com/egohygiene/flow/releases/download/v' + version + "/" + item["archive"] + '"',
                indent + 'sha256 "' + item["archive_sha256"] + '"']
    macs = [target for target in TARGETS[:2] if target in by_target]
    if macs:
        lines += ["  on_macos do"]
        for target in macs:
            lines += ["    on_" + ("arm" if target.startswith("aarch64") else "intel") + " do"]
            lines += native(by_target[target], "      ")
            lines += ["    end"]
        if len(macs) == 1:
            lines += ["    depends_on arch: :" + ("arm64" if macs[0].startswith("aarch64") else "x86_64")]
        lines += ["  end", ""]
    if TARGETS[2] in by_target:
        lines += ["  on_linux do", "    depends_on arch: :x86_64"] + native(by_target[TARGETS[2]], "    ") + ["  end", ""]
    if not macs:
        lines += ["  depends_on :linux", ""]
    elif TARGETS[2] not in by_target:
        lines += ["  depends_on :macos", ""]
    lines += ["  def install", '    libexec.install Dir["*"]', '    bin.install_symlink libexec/"bin/flow"',
              '    pkgshare.install_symlink libexec/"contracts"', "  end", "", "  def caveats", "    <<~EOS",
              "      Install the matching provider separately for selected workflows.",
              "      For upscaling, register exact Flow/Aniflow kegs with brew-register,",
              "      then explicitly suite-install the returned pinned copy request.",
              "      Use the retained installed Flow binary and exact receipt in the project.",
              "      No provider/model is downloaded during formula installation.",
              "      Aniflow still requires exact FFmpeg/ffprobe8.0.1 and native GPU/runtime checks.",
              "      Preserve XDG managed caches and private project runs across upgrades.",
              "      Homebrew installation alone does not authenticate or qualify a suite route.",
              "    EOS", "  end", "", "  test do",
              '    value = JSON.parse(Utils.safe_popen_read(bin/"flow", "release-contract", "--format", "json"))',
              '    assert_equal "flow.command-result/v1", value.fetch("schema_version")',
              '    assert_equal "complete", value.fetch("outcome")', '    assert_equal 0, value.fetch("exit_code")',
              '    descriptor = value.fetch("result")', '    assert_equal "flow", descriptor.fetch("tool")',
              '    assert_equal version.to_s, descriptor.fetch("version")',
              '    assert_includes descriptor.fetch("commands"), "upscale-run"',
              '    assert_includes descriptor.fetch("commands"), "brew-register"', "  end", "end", ""]
    return "\n".join(lines).encode()

def generate(request_path, output, source=owner.ROOT):
    raw = owner.read(request_path, 131072)
    request = json.loads(raw)
    owner.require(set(request) == {"schema_version", "packages"} and request["schema_version"] == "flow.homebrew-package-selection/v1",
                  "closed exact package selection required")
    selected = request["packages"]
    owner.require(isinstance(selected, list) and 1 <= len(selected) <= 3, "nonempty bounded package selection required")
    prepared, assets, version, revision, targets, total = {}, [], None, None, set(), 0
    for item in selected:
        owner.require(set(item) == {"directory", "manifest_sha256"} and HASH.fullmatch(item["manifest_sha256"]), "closed pinned package required")
        directory = Path(item["directory"])
        owner.require(directory.is_absolute(), "absolute package directory required")
        manifest = owner.verify(directory, item["manifest_sha256"])
        target = manifest["target"]
        owner.require(target not in targets, "duplicate package target")
        targets.add(target)
        if version is None:
            version, revision = manifest["version"], manifest["source_revision"]
        owner.require(manifest["version"] == version and manifest["source_revision"] == revision, "mixed package source/version refused")
        descriptor = owner.read(directory / manifest["compiled_descriptor"], owner.MAX_JSON)
        description = json.loads(descriptor)
        owner.require({"upscale-prepare", "managed-run", "upscale-plan", "upscale-run", "upscale-status", "brew-register"} <=
                      set(description["commands"]), "package descriptor lacks the source upscale/Homebrew interfaces")
        binary = owner.read(directory / manifest["primary_binary"])
        files = {"bin/flow": binary, "contracts/flow-release-contract-v1.json": descriptor,
                 "cohort/provider-cohort.json": owner.read(directory / manifest["provider_cohort"], 1048576),
                 "LICENSE": owner.read(directory / "LICENSE", owner.MAX_JSON),
                 "THIRD_PARTY_NOTICES.txt": owner.read(directory / "THIRD_PARTY_NOTICES.txt", owner.MAX_JSON),
                 "evidence/flow-release-manifest-v1.json": owner.read(directory / owner.MANIFEST, owner.MAX_JSON),
                 "evidence/SHA256SUMS": owner.read(directory / "SHA256SUMS", owner.MAX_JSON),
                 "evidence/flow-sbom.spdx.json": owner.read(directory / "flow-sbom.spdx.json", owner.MAX_JSON)}
        data = archive(files)
        owner.require(len(data) <= owner.MAX_FILE, "single Homebrew archive exceeds the owned file bound")
        total += len(data)
        owner.require(total <= 2147483648, "adapter archive budget exceeded")
        name = "flow-v" + version + "-" + target + "-homebrew.tar.gz"
        prepared[name] = data
        assets.append({"target": target, "archive": name, "archive_sha256": owner.sha(data),
                       "executable_sha256": owner.sha(binary), "descriptor_sha256": owner.sha(descriptor),
                       "source_revision": revision, "byte_count": len(data), "executable_byte_count": len(binary),
                       "descriptor_byte_count": len(descriptor), "package_manifest_sha256": item["manifest_sha256"]})
        owner.verify(directory, item["manifest_sha256"])
    owner.require(owner.read(request_path, 131072) == raw, "package selection changed")
    assets.sort(key=lambda a: TARGETS.index(a["target"]))
    text = formula(assets, version, revision)
    root = Path(output).absolute()
    for item in selected:
        directory = Path(item["directory"])
        owner.require(not root.is_relative_to(directory) and not directory.is_relative_to(root), "adapter output overlaps a selected package")
    owner.require(not root.is_relative_to(Path(request_path).absolute()), "adapter output overlaps request")
    root = owner.fresh(root, source)
    for name, data in prepared.items():
        owner.put(root / name, data)
    owner.put(root / "flow.rb", text)
    record = {"schema": "flow.homebrew-adapter/v1", "repository": "egohygiene/flow", "version": version,
              "source_revision": revision, "selection_sha256": owner.sha(raw), "assets": assets,
              "formula_sha256": owner.sha(text), "verification": "exact_owned_package_bytes_only",
              "publication_performed": False, "homebrew_executed": False, "native_qualification_established": False}
    record_bytes = owner.json_bytes(record)
    records = {name: owner.sha(owner.read(root/name)) for name in [*prepared, "flow.rb"]}
    records["homebrew-adapter.json"] = owner.sha(record_bytes)
    owner.put(root / "SHA256SUMS", "".join(records[n] + "  " + n + "\n" for n in sorted(records)).encode())
    owner.put(root / "homebrew-adapter.json", record_bytes)  # completion marker last
    return record

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--request", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    print(json.dumps(generate(args.request, args.output), sort_keys=True))

if __name__ == "__main__":
    main()
