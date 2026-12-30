import { execFileSync } from "node:child_process";
import {
  copyFileSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { join, resolve } from "node:path";
import { appVersion, out, root, targets, writeChecksum } from "./build-artifacts.mjs";

if (process.platform !== "linux" || process.arch !== "x64")
  throw Error("Build the Linux x64 package on Linux x64");
process.chdir(root);
appVersion();
execFileSync(
  "cargo",
  ["build", "--release", "--locked", "--features", "custom-protocol", "--bin", "packpilot"],
  { stdio: "inherit" },
);
const target = resolve(process.env.CARGO_TARGET_DIR ?? "target");
const stage = mkdtempSync(join(target, "linux-"));
const executable = join(target, "release", "packpilot");
const platform = readFileSync(executable).subarray(0, 20);
if (platform.toString("hex", 0, 6) !== "7f454c460201" || platform.readUInt16LE(18) !== 62)
  throw Error("Expected an x86-64 ELF executable");
copyFileSync(executable, join(stage, "PackPilot"));
const notices = [
  "LICENSE",
  "THIRD_PARTY.md",
  "ui/icons/LICENSE",
  "ui/OFL-SofiaSansSemiCondensed.txt",
  "ui/CHANGES.txt",
];
writeFileSync(
  join(stage, "LICENSE.txt"),
  notices.map((file) => readFileSync(file, "utf8")).join("\n\n"),
);
writeFileSync(
  join(stage, "START.txt"),
  [
    "PackPilot | Linux x64",
    "",
    "Getestet unter Ubuntu 24.04 mit GTK 3 und WebKitGTK 4.1.",
    "Für den Gerätezugang brauchst du einen entsperrten Secret Service, z. B. GNOME Keyring.",
    "Entpacke das ZIP in einen eigenen beschreibbaren Ordner und starte ./PackPilot.",
    "Falls dein Entpacker das Ausführungsrecht entfernt hat, aktiviere es in den Dateieigenschaften.",
    "Bei Wine oder Proton wählst du den Spielordner innerhalb der jeweiligen Umgebung.",
    "Die Lizenzhinweise stehen in LICENSE.txt.",
    "",
  ].join("\n"),
);
const filename = targets["linux-x86_64"];
const archive = join(stage, filename);
execFileSync("zip", ["-X", "-q", filename, "PackPilot", "LICENSE.txt", "START.txt"], { cwd: stage });
mkdirSync(out, { recursive: true });
copyFileSync(archive, join(out, filename));
writeChecksum(join(out, filename));
