// Exercise the local source build with fixed, synthetic, read-only commands.
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {isAbsolute, join} from "node:path";
import {document, requireCheck} from "./hevc_contract.mjs";
import {checkReport, reportFixture} from "./studio_report_contract.mjs";
import {checkStudio, studioCases} from "./studio_contract.mjs";

const flow = process.argv[2];
requireCheck(process.argv.length === 3 && isAbsolute(flow), "Supply one absolute, trusted Flow binary path");
const read = name => readFileSync(new URL("../examples/publishing/" + name + ".json", import.meta.url), "utf8");
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const preset = read("studio");
const tests = studioCases(document(preset), document(read("work")));
const root = mkdtempSync(join(realpathSync(tmpdir()), "flow-studio-"));
try {
  const settings = join(root, "studio.json");
  writeFileSync(settings, preset, {flag: "wx", mode: 0o600});
  const expected = ["studio.json"];
  for (const [i, test] of tests.entries()) {
    // A canonical, existing parent lets live planning reach the installation gate.
    if (test.command !== "project-cascade") test.work.workspace = join(root, "never-created");
    const name = "work-" + i + ".json";
    const selection = join(root, name);
    const work = JSON.stringify(test.work);
    writeFileSync(selection, work, {flag: "wx", mode: 0o600});
    expected.push(name);
    const child = spawnSync(flow, [test.command, "--preset", settings, "--selection", selection,
      "--format", "json"], {encoding: "utf8", timeout: 15000, maxBuffer: 1048576, shell: false});
    requireCheck(!child.error && !child.signal && child.status !== null, test.name + " could not run");
    checkStudio(test, child.status, document(child.stdout), sha(preset), sha(work));
    requireCheck(JSON.stringify(readdirSync(root).sort()) === JSON.stringify([...expected].sort()) &&
      readFileSync(settings, "utf8") === preset && readFileSync(selection, "utf8") === work,
      "Unexpected local changes");
    console.log("PASS  " + test.name);
  }
  const folder = join(root, "package");
  mkdirSync(folder);
  mkdirSync(join(folder, "archive"));
  const data = Buffer.from("synthetic bytes for receipt tests only");
  const fixture = reportFixture(sha(data), data.length);
  const manifest = JSON.stringify(fixture, null, 2) + "\n";
  const output = join(folder, fixture.files[0].path);
  writeFileSync(output, data, {flag: "wx", mode: 0o600});
  writeFileSync(join(folder, "manifest.json"), manifest, {flag: "wx", mode: 0o600});
  const runReport = () => spawnSync(flow, ["studio-report", "--directory", folder,
    "--manifest-sha256", sha(manifest), "--format", "json"],
    {encoding: "utf8", timeout: 15000, maxBuffer: 1048576, shell: false});
  const checked = runReport();
  checkReport(checked.status, document(checked.stdout), sha(manifest), fixture, root);
  writeFileSync(output, Buffer.alloc(data.length, 42));
  const refused = runReport();
  const error = document(refused.stdout);
  requireCheck(refused.status === 3 && error.command === "studio-report" && error.result === null &&
    error.diagnostics[0].code === "stale_plan", "Studio accepted tampered bytes or failed unexpectedly");
  console.log(tests.length + " selection cases and two synthetic report checks passed. No media qualification.");
} finally {
  rmSync(root, {recursive: true, force: true});
}
