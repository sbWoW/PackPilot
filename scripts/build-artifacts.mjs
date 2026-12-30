import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { fileURLToPath } from "node:url";

export const root = fileURLToPath(new URL("../", import.meta.url));
export const out = join(root, "out");
export const macBundle = "PackPilot.app";
export const macArchive = macBundle + ".tar.gz";
export const stableVersion = /^(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)$/;
export const targets = {
  "windows-x86_64": "PackPilot-Windows-x64.zip",
  "darwin-aarch64": "PackPilot-macOS-arm64.zip",
  "darwin-x86_64": "PackPilot-macOS-x86_64.zip",
};

export function appVersion() {
  const tauri = JSON.parse(readFileSync(join(root, "tauri.conf.json"), "utf8"));
  const manifest = readFileSync(join(root, "Cargo.toml"), "utf8");
  const cargo = manifest.split("[package]")[1]?.split(/^\[/m)[0];
  const version = JSON.parse(
    readFileSync(join(root, "package.json"), "utf8"),
  ).version;
  const lockVersion = JSON.parse(
    readFileSync(join(root, "package-lock.json"), "utf8"),
  ).packages[""].version;
  if (
    typeof version !== "string" ||
    version.length > 64 ||
    !stableVersion.test(version) ||
    version !== tauri.version ||
    version !== lockVersion ||
    version !== cargo?.match(/^version\s*=\s*"([^"]+)"$/m)?.[1]
  ) {
    throw Error(
      "Match the stable version in Cargo.toml, tauri.conf.json and the npm package files",
    );
  }
  return version;
}

export function writeChecksum(path) {
  const digest = sha256(readFileSync(path));
  const file = basename(path);
  writeFileSync(path + ".sha256", digest + "  " + file + "\n");
  console.log(file, digest);
}

export function sha256(contents) {
  return createHash("sha256").update(contents).digest("hex");
}
