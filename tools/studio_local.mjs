// Local operation helpers. Only caller-selected executable files are launched.
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {accessSync, closeSync, constants, lstatSync, mkdirSync, openSync, readFileSync, readSync, realpathSync, writeFileSync} from "node:fs";
import {dirname, isAbsolute, join, resolve, sep} from "node:path";
import {document, requireCheck} from "./hevc_contract.mjs";
import {flowValue} from "./studio_media_contract.mjs";

export function canonical(path, directory = false) {
  requireCheck(typeof path === "string" && isAbsolute(path) && !/[\0-\x1f\x7f]/.test(path) &&
    realpathSync(path) === path && (directory ? lstatSync(path).isDirectory() : lstatSync(path).isFile()),
    "Use an absolute canonical " + (directory ? "directory" : "file"));
  return path;
}

export function fresh(path, protectedPaths) {
  requireCheck(isAbsolute(path) && resolve(path) === path && !/[\0-\x1f\x7f]/.test(path) &&
    protectedPaths.every(p => path !== p && !path.startsWith(p + sep) && !p.startsWith(path + sep)),
    "Use a fresh absolute directory separate from tools and inputs");
  canonical(dirname(path), true);
  mkdirSync(path, {mode: 0o700});
  return canonical(path, true);
}

export function fileHash(file) {
  const digest = createHash("sha256"), buffer = Buffer.alloc(1024 * 1024);
  const fd = openSync(canonical(file), "r");
  try {
    for (;;) {
      const n = readSync(fd, buffer, 0, buffer.length, null);
      if (!n) return digest.digest("hex");
      digest.update(buffer.subarray(0, n));
    }
  } finally { closeSync(fd); }
}

export function readJson(file) {
  requireCheck(lstatSync(canonical(file)).size <= 16777216, "Document too large");
  return document(readFileSync(file, "utf8"));
}

export function writeJson(file, value) {
  writeFileSync(file, JSON.stringify(value, null, 2) + "\n", {flag: "wx", mode: 0o600});
}

export function local(binary, args, timeout = 60000, expected = 0) {
  return runLocal(binary, args, timeout, [expected]).stdout;
}

export function runLocal(binary, args, timeout, allowedExitCodes) {
  accessSync(canonical(binary), constants.X_OK);
  const env = {...process.env};
  delete env.FFREPORT;
  const result = spawnSync(binary, args, {shell: false, timeout, encoding: "utf8", maxBuffer: 16777216,
    env, stdio: ["ignore", "pipe", "pipe"]});
  requireCheck(!result.error && !result.signal && allowedExitCodes.includes(result.status),
    args[0] + " failed (exit " + result.status + "). " +
      (result.error?.message || result.stderr || result.stdout || result.signal || "").slice(0, 1536));
  return result;
}

export function invoke(binary, command, args) {
  const status = command === "studio-report" ? 9 : 0;
  const output = local(binary, [command, ...args, "--format", "json"], 900000, status);
  return flowValue(command, status, document(output));
}

export function encoders(directory, pinned) {
  canonical(directory, true);
  const tools = {};
  for (const name of ["ffmpeg", "ffprobe"]) {
    const binary = join(directory, name);
    const version = local(binary, ["-version"]).split(/\s+/);
    requireCheck(version[0] === name && version[1] === "version" && version[2] &&
      (!pinned || /^8\.0\.1(?:-|$)/.test(version[2])), "Live import needs FFmpeg and FFprobe 8.0.1");
    tools[name] = {binary, version: version[2], sha256: fileHash(binary)};
  }
  return tools;
}

export function probe(binary, media, countFrames = false) {
  // No playlists, nested media or network protocols in this local MP4 pilot.
  return document(local(binary, ["-v", "error", "-protocol_whitelist", "file",
    "-f", "mov", ...(countFrames ? ["-count_frames"] : []),
    "-show_streams", "-show_format", "-of", "json", canonical(media)]));
}
