import { execFileSync } from "node:child_process";
import { createPrivateKey, createPublicKey, sign, verify } from "node:crypto";
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { join, resolve } from "node:path";
import {
  appVersion,
  macArchive,
  root,
  sha256,
  stableVersion,
  targets,
  writeChecksum,
} from "./build-artifacts.mjs";

const version = appVersion();
const [input, output] = process.argv.slice(2);
if (input === "--check-packages" && output && process.argv.length === 4) {
  for (const [target, filename] of Object.entries(targets)) {
    readBuild(output, target, filename);
    console.log("Verified", filename);
  }
  process.exit(0);
}
const checkReleaseOrder = input === "--check-release-order";
const checkOnly = input === "--check-tag" || checkReleaseOrder;
const tag = checkOnly ? output : process.env.GITHUB_REF_NAME;
if (tag !== "v" + version)
  throw Error("The release tag must equal v" + version);
if (process.argv.length !== 4) {
  throw Error(
    "Usage: node scripts/release-app.mjs (--check-tag | --check-release-order) TAG | --check-packages BUILD_DIR | BUILD_DIR RELEASE_DIR",
  );
}
if (checkReleaseOrder) {
  const current = version.split(".").map(BigInt);
  for (const publishedTag of readFileSync(0, "utf8").split(/\r?\n/)) {
    const publishedVersion = publishedTag.replace(/^v/, "");
    if (!stableVersion.test(publishedVersion)) continue;
    const previous = publishedVersion.split(".").map(BigInt);
    const difference = current
      .map((part, i) => part - previous[i])
      .find((part) => part !== 0n);
    if (difference === undefined || difference < 0n) {
      throw Error("The release tag must be newer than " + publishedTag);
    }
  }
}
if (checkOnly) process.exit(0);

const {
  APP_RELEASE_SIGNING_KEY: appSeed,
  TAURI_SIGNING_PRIVATE_KEY: tauriKey,
  TAURI_SIGNING_PRIVATE_KEY_PASSWORD: tauriPassword = "",
  ...toolEnv
} = process.env;
if (!appSeed || !tauriKey) throw Error("The release signing keys are required");
const seed = decode(appSeed.trim(), "app signing seed");
if (seed.length !== 32) throw Error("The app signing seed must be 32 bytes");
// PKCS#8 representation of a raw Ed25519 seed for Node's signing API.
const pkcs8 = Buffer.concat([
  Buffer.from("302e020100300506032b657004220420", "hex"),
  seed,
]);
const privateKey = createPrivateKey({
  key: pkcs8,
  format: "der",
  type: "pkcs8",
});
const publicKey = createPublicKey(privateKey);
const expectedKey = readFileSync(join(root, "app-release.pub"), "utf8").trim();
if (
  publicKey.export({ format: "jwk" }).x !==
  decode(expectedKey, "app public key").toString("base64url")
) {
  throw Error("The app signing key does not match app-release.pub");
}

const tauriPublic = readFileSync(join(root, "tauri-app.pub"), "utf8").trim();
const config = JSON.parse(readFileSync(join(root, "tauri.conf.json"), "utf8"));
if (
  config.plugins.updater.pubkey !== tauriPublic ||
  !config.plugins.updater.requireSignedVersion
) {
  throw Error(
    "The Tauri updater must use tauri-app.pub and require a signed version",
  );
}
const buildDir = resolve(input);
const releaseDir = resolve(output);
mkdirSync(releaseDir);
const verifyDir = mkdtempSync(join(buildDir, "verify-"));
const publicFile = join(verifyDir, "tauri.pub");
writeFileSync(publicFile, decode(tauriPublic, "Tauri public key"));
const published = Math.floor(Date.now() / 1000);

for (const [target, filename] of Object.entries(targets)) {
  const { download, bytes, archive } = readBuild(buildDir, target, filename);
  const signature = archive ? signMac(archive) : "";
  const digest = sha256(bytes);
  const payload = JSON.stringify({
    target,
    version,
    published,
    bytes: bytes.length,
    sha256: digest,
    notes: [],
    signature,
  });
  const manifestSignature = sign(null, Buffer.from(payload), privateKey);
  if (!verify(null, Buffer.from(payload), publicKey, manifestSignature)) {
    throw Error("App manifest signature verification failed");
  }
  const dest = join(releaseDir, filename);
  writeFileSync(dest, download);
  writeChecksum(dest);
  writeFileSync(join(releaseDir, target + "-" + digest), bytes);
  writeFileSync(
    join(releaseDir, target + ".json"),
    JSON.stringify({
      signature: manifestSignature.toString("base64"),
      payload,
    }) + "\n",
  );
}

function decode(text, name) {
  const bytes = Buffer.from(text, "base64");
  if (!text || bytes.toString("base64") !== text)
    throw Error("Invalid " + name);
  return bytes;
}

function readBuild(root, target, filename) {
  const dir = join(root, "packpilot-" + target);
  const zip = join(dir, filename);
  const download = readPackage(zip);
  const checksum = readFileSync(zip + ".sha256", "utf8").trim();
  if (checksum !== sha256(download) + "  " + filename)
    throw Error("Build checksum mismatch for " + filename);
  if (download.readUInt32LE(0) !== 0x04034b50)
    throw Error("Expected a ZIP: " + filename);
  const archive = target.startsWith("darwin-") ? join(dir, macArchive) : null;
  const bytes = archive ? readPackage(archive) : download;
  if (archive && bytes.readUInt16BE(0) !== 0x1f8b)
    throw Error("Expected a compressed macOS updater archive");
  return { download, bytes, archive };
}

function readPackage(path) {
  const entry = statSync(path);
  if (!entry.isFile() || entry.size < 4 || entry.size > 64 * 1024 * 1024) {
    throw Error("Unexpected app archive size: " + path);
  }
  return readFileSync(path);
}

function signMac(archive) {
  try {
    execFileSync(
      join(root, "node_modules", ".bin", "tauri"),
      ["signer", "sign", "--app-version", version, archive],
      {
        cwd: root,
        env: {
          ...toolEnv,
          TAURI_SIGNING_PRIVATE_KEY: tauriKey,
          TAURI_SIGNING_PRIVATE_KEY_PASSWORD: tauriPassword,
        },
        stdio: "ignore",
      },
    );
  } catch {
    throw Error(
      "Tauri signing failed. Check the Tauri signing key and password.",
    );
  }

  const encoded = readFileSync(archive + ".sig", "utf8").trim();
  if (encoded.length > 4096) throw Error("Unexpected Tauri signature size");
  const decoded = decode(encoded, "Tauri signature");
  const signatureFile = join(verifyDir, "tauri.minisig");
  writeFileSync(signatureFile, decoded);
  try {
    execFileSync(
      "rsign",
      ["verify", archive, "-p", publicFile, "-x", signatureFile],
      {
        env: toolEnv,
        stdio: "ignore",
      },
    );
  } catch {
    throw Error(
      "Tauri signature verification failed. Check that the key matches tauri-app.pub.",
    );
  }
  const comment = decoded.toString("utf8").split(/\r?\n/)[2];
  if (
    !comment?.startsWith("trusted comment: ") ||
    !comment.split("\t").includes("version:" + version)
  ) {
    throw Error("The Tauri signature does not cover the expected version");
  }
  return encoded;
}
