import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import {
  appVersion,
  macArchive,
  macBundle,
  out,
  root,
  targets,
  writeChecksum,
} from "./build-artifacts.mjs";

if (process.platform !== "darwin") throw Error("The macOS ZIP requires macOS");
const release = process.env.PACKPILOT_UPDATE_ARCHIVE === "1";
const version = appVersion();
process.chdir(root);
const target = resolve(process.env.CARGO_TARGET_DIR ?? "target");
const bundleDir = join(target, "release", "bundle", "macos");
const bundle = join(bundleDir, macBundle);
const binary = join(bundle, "Contents", "MacOS", "packpilot");
const arch = execFileSync("lipo", ["-archs", binary], {
  encoding: "utf8",
}).trim();
const expected = process.arch === "arm64" ? "arm64" : "x86_64";
if (arch !== expected) throw Error("Unexpected macOS architecture: " + arch);
const bundleVersion = execFileSync(
  "plutil",
  [
    "-extract",
    "CFBundleShortVersionString",
    "raw",
    join(bundle, "Contents", "Info.plist"),
  ],
  { encoding: "utf8" },
).trim();
if (bundleVersion !== version)
  throw Error("Unexpected macOS bundle version: " + bundleVersion);

const run = (bin, args, env = process.env) =>
  execFileSync(bin, args, { env, stdio: "inherit" });
const conf = JSON.parse(readFileSync("tauri.conf.json", "utf8"));
if (
  !process.env.APPLE_SIGNING_IDENTITY &&
  !conf.bundle.macOS?.signingIdentity
) {
  run("codesign", ["--force", "--sign", "-", bundle]);
}
run("codesign", ["--verify", "--strict", bundle]);

mkdirSync(out, { recursive: true });
const targetName = arch === "arm64" ? "darwin-aarch64" : "darwin-x86_64";
const zip = join(out, targets[targetName]);
run("ditto", ["-c", "-k", "--keepParent", bundle, zip]);
run("unzip", ["-tq", zip]);
writeChecksum(zip);
if (release) {
  run("tar", ["-czf", join(out, macArchive), "-C", bundleDir, macBundle], {
    ...process.env,
    COPYFILE_DISABLE: "1",
  });
}
