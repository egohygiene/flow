// Exercise the local source build with fixed, synthetic, read-only commands.
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {isAbsolute, join} from "node:path";
import {document, requireCheck} from "./hevc_contract.mjs";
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
  console.log(tests.length + " checks passed. Synthetic preview and refusal checks only.");
} finally {
  rmSync(root, {recursive: true, force: true});
}
