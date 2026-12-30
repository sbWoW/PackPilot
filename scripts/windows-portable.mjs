import { execFileSync } from "node:child_process";
import {
  copyFileSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import {
  appVersion,
  out,
  root,
  targets,
  writeChecksum,
} from "./build-artifacts.mjs";

const native = process.platform === "win32";
appVersion();
process.chdir(root);

const triple = native ? "x86_64-pc-windows-msvc" : "x86_64-pc-windows-gnullvm";
const target = resolve(
  process.env.CARGO_TARGET_DIR ?? "target",
  "windows-portable",
);
const env = { ...process.env, CARGO_TARGET_DIR: target };
env.CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS ??=
  "-C target-feature=+crt-static";
if (!native) {
  env.CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER ??=
    "x86_64-w64-mingw32-clang";
  env.CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_RUSTFLAGS ??=
    "-C link-arg=-static";
}
const run = (binary, args) =>
  execFileSync(binary, args, { env, stdio: "inherit" });
run("cargo", [
  "build",
  "--locked",
  "--target",
  triple,
  "--release",
  "--features",
  "custom-protocol",
  "--bin",
  "packpilot",
]);

const metadata = JSON.parse(
  execFileSync(
    "cargo",
    [
      "metadata",
      "--format-version",
      "1",
      "--locked",
      "--filter-platform",
      triple,
    ],
    { env, encoding: "utf8", maxBuffer: 32 * 1024 * 1024 },
  ),
);
const loaders = metadata.packages.filter(
  (pkg) => pkg.name === "webview2-com-sys",
);
if (loaders.length !== 1) throw Error("Expected one WebView2 loader package");
const loader = join(
  dirname(loaders[0].manifest_path),
  "x64",
  "WebView2Loader.dll",
);
const executable = join(target, triple, "release", "packpilot.exe");
for (const binary of [executable, loader]) {
  const pe = readFileSync(binary);
  const header = pe.length >= 64 ? pe.readUInt32LE(60) : pe.length;
  if (
    pe.toString("ascii", 0, 2) !== "MZ" ||
    !pe
      .subarray(header, header + 6)
      .equals(Buffer.from([0x50, 0x45, 0, 0, 0x64, 0x86]))
  ) {
    throw Error("Expected an AMD64 PE file: " + binary);
  }
}

const stage = mkdtempSync(join(target, "package-"));
const files = [
  "PackPilot.exe",
  "WebView2Loader.dll",
  "LICENSE.txt",
  "START.txt",
];
copyFileSync(executable, join(stage, files[0]));
copyFileSync(loader, join(stage, files[1]));
const notices = [
  "LICENSE",
  "THIRD_PARTY.md",
  "ui/icons/LICENSE",
  "ui/OFL-SofiaSansSemiCondensed.txt",
  "ui/CHANGES.txt",
];
writeFileSync(
  join(stage, files[2]),
  notices.map((path) => readFileSync(path, "utf8")).join("\n\n"),
);
writeFileSync(
  join(stage, files[3]),
  "\ufeff" +
    [
      "PackPilot | Windows x64",
      "",
      "1. Das ZIP-Archiv vollständig in einen eigenen, beschreibbaren Ordner entpacken.",
      "2. PackPilot.exe starten. Alle Dateien zusammenlassen.",
      "3. Unter „Aktivierung“ den vollständigen Einladungslink einfügen.",
      "4. In der App den Installationsordner auswählen und die Installation starten.",
      "",
      "Bei fehlender Microsoft Edge WebView2-Laufzeit den offiziellen Microsoft-Download verwenden.",
      "https://developer.microsoft.com/microsoft-edge/webview2/#download",
      "",
      "PackPilot steht unter der MIT-Lizenz. Hinweise zu Drittanbietern findest du in LICENSE.txt.",
      "",
    ].join("\r\n"),
);

const tar = native
  ? join(process.env.SystemRoot, "System32", "tar.exe")
  : "tar";
const name = targets["windows-x86_64"];
const zip = join(stage, name);
run(tar, ["-a", "-cf", zip, "-C", stage, ...files]);
const entries = execFileSync(tar, ["-tf", zip], { encoding: "utf8" })
  .trim()
  .split(/\r?\n/);
if (
  readFileSync(zip).readUInt32LE(0) !== 0x04034b50 ||
  entries.length !== files.length ||
  entries.some((file, i) => file !== files[i])
) {
  throw Error("Unexpected Windows portable ZIP contents");
}
mkdirSync(out, { recursive: true });
copyFileSync(zip, join(out, name));
writeChecksum(join(out, name));
