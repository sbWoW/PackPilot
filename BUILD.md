# PackPilot bauen und veröffentlichen

## Testen und bauen

**GitHub Actions läuft ausschließlich im öffentlichen Repository `sbWoW/PackPilot`.** Alle Jobs prüfen den Repository-Namen und die Sichtbarkeit aus dem Ereignis. Solange das Repository privat ist oder die Sichtbarkeit fehlt, werden Tests, Builds und Veröffentlichungen übersprungen. Das gilt auch für manuelle Starts. In dieser Phase lokal bauen und testen.

Nach der öffentlichen Freigabe den ersten Lauf unter **Actions → Build PackPilot → Run workflow** auf `main` starten. Die Workflows verwenden [GitHubs Standard-Runner](https://docs.github.com/en/billing/concepts/product-billing/github-actions).

Der Workflow **Build PackPilot** startet bei Branch-Pushes und kann unter **Actions** manuell gestartet werden. Er verwendet Node.js 24 und die beiden Lockfiles. Die Browser- und Rust-Basistests auf Ubuntu starten parallel zu den drei Desktop-Builds. Die nativen Tests und die Paketierung teilen sich das Cargo-Release-Profil und das Zielverzeichnis. Unter Windows und Linux prüft jeweils ein Test das fertige portable ZIP.

| Plattform           | GitHub-Runner    | ZIP                          |
| ------------------- | ---------------- | ---------------------------- |
| Windows x64         | `windows-2025`   | `PackPilot-Windows-x64.zip`  |
| macOS Apple Silicon | `macos-26`       | `PackPilot-macOS-arm64.zip`  |
| Linux x64           | `ubuntu-24.04`   | `PackPilot-Linux-x64.zip`     |

Die ZIPs und SHA-256-Prüfsummen stehen im jeweiligen Workflow-Lauf unter **Artifacts**. Das macOS-Artefakt enthält zusätzlich das Updatearchiv `PackPilot.app.tar.gz`. Build und Tests brauchen weder Signierschlüssel noch Zugangsdaten zu einer Paketquelle.

Für lokale Tests und Builds Node.js 24, eine aktuelle stabile Rust-Toolchain und Chrome installieren. Für einen Desktop-Build zusätzlich die Voraussetzungen der jeweiligen Plattform einrichten. Unter Windows gehören dazu die MSVC-Toolchain, die Visual Studio C++ Build Tools, ein Windows SDK und Microsoft Edge WebView2. Unter macOS werden die Xcode Command Line Tools benötigt. [Tauri-Systemvoraussetzungen](https://v2.tauri.app/start/prerequisites/)

```sh
npm ci
npm test
node --test tests/release-build.test.mjs
cargo test --locked --workspace --no-default-features
```

Auf einem Windows-x64-System erzeugt `npm run windows:portable` ein ZIP in `out/` mit `PackPilot.exe`, `WebView2Loader.dll`, `LICENSE.txt` und `START.txt`. Das gesamte ZIP in einen beschreibbaren Ordner entpacken und dort `PackPilot.exe` starten. Die EXE erhält im Standardbuild keine Authenticode-Signatur.

Für den lokalen Windows-Build auf einem Mac benötigt derselbe Befehl eine Rust-Toolchain mit dem Ziel `x86_64-pc-windows-gnullvm`, LLVM-MinGW mit `x86_64-w64-mingw32-clang` im Suchpfad und bsdtar als `tar`. Mit `cargo test --locked --bin packpilot --features custom-protocol portable::tests::real_windows_package -- --ignored --exact` lässt sich das erzeugte Archiv auf dem Build-Rechner durch den Update-Entpacker prüfen.

Unter Linux x64 erzeugt `npm run linux:portable` ein ZIP mit `PackPilot`, `LICENSE.txt` und `START.txt`. Die dynamischen Systembibliotheken stammen aus Ubuntu 24.04. Die Build-Abhängigkeiten stehen im Schritt „Install Linux desktop dependencies“ des [Workflows](.github/workflows/build.yml). Zur Laufzeit werden GTK 3, WebKitGTK 4.1, OpenSSL, D-Bus und ein Secret Service benötigt. Der Client prüft den Schlüsselbund vor dem Einlösen einer Einladung.

Der erste Test prüft das echte ZIP im Update-Entpacker. Der zweite startet die gepackte App in einer eigenen D-Bus-Sitzung mit virtuellem Bildschirm und prüft das Startsignal und den Schlüsselbund. Führe ihn in einer isolierten Linux-Testumgebung aus.

```sh
cargo test --release --locked --bin packpilot --features custom-protocol portable::tests::real_linux_package -- --ignored --exact
xvfb-run -a dbus-run-session -- bash scripts/linux-smoke.sh
```

Auf einem Mac mit Apple Silicon erzeugen die folgenden Befehle das ZIP für arm64. Es enthält `PackPilot.app` mit einer Ad-hoc-Codesignatur. Eine Developer-ID-Signatur und Apple-Notarisierung sind im Standardworkflow nicht eingerichtet.

```sh
npm run build -- -- --locked
node scripts/macos-package.mjs
```

## Geschützte Release-Umgebung einrichten

Unter **Settings → Environments** im Repository `sbWoW/PackPilot` eine Umgebung namens `app-release` anlegen. Unter **Deployment branches and tags** die Option **Selected branches and tags** auswählen und genau die Tag-Regel `v*` hinzufügen. Mit **Required reviewers** die Veröffentlichung bestätigen lassen und das Umgehen der Schutzregeln für Administratoren deaktivieren. Die Berechtigung zum Erstellen und Ändern von `v*`-Tags im Repository auf die Release-Verantwortlichen beschränken.

Die Signierschlüssel erst hinter den eingerichteten Schutzregeln hinterlegen. [GitHub-Dokumentation zu Umgebungen](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments)

In `app-release` diese **Environment secrets** hinterlegen und die privaten Schlüssel außerhalb des Repositorys gesichert aufbewahren.

| Secret                               | Wert                                                            |
| ------------------------------------ | --------------------------------------------------------------- |
| `APP_RELEASE_SIGNING_KEY`            | Standard-Base64 des 32-Byte-Ed25519-Seeds für `app-release.pub` |
| `TAURI_SIGNING_PRIVATE_KEY`          | Inhalt des privaten Tauri-Schlüssels zu `tauri-app.pub`         |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Passwort des Tauri-Schlüssels, falls gesetzt                    |

Die öffentlichen Schlüssel `app-release.pub` und `tauri-app.pub` sind Bestandteil des Repositorys. Der Tauri-Schlüssel in `tauri.conf.json` muss `tauri-app.pub` entsprechen. Für Releases verwendet GitHub Actions den integrierten `GITHUB_TOKEN` mit Schreibrecht für `contents` im Veröffentlichungsjob.

## Release erstellen

1. Die Version in `Cargo.toml`, `Cargo.lock`, `tauri.conf.json`, `package.json` und `package-lock.json` abgleichen. Sie muss neuer als alle veröffentlichten stabilen Versionen sein. Auf den erfolgreichen **Build PackPilot** des Pushs auf `main` warten. Alle vier Jobs müssen grün sein.
2. Optional unter **Actions → Release PackPilot → Run workflow** auf `main` die Paketauswahl und den Download prüfen. Dieser Probelauf überspringt die geschützte Umgebung, Signierung und Veröffentlichung.
3. Den geprüften Commit ohne CI-Skip-Anweisung mit dem passenden Versionstag versehen und den Tag pushen. **Release PackPilot** vergleicht den Commit des Tags mit dem erfolgreichen Push auf `main` und prüft die drei Pakete. Fehlen Artefakte oder sind sie abgelaufen, den ursprünglichen Push-Build auf GitHub erneut ausführen und danach die Release-Prüfung wiederholen. Ein manuell gestarteter Build ist keine Release-Quelle.
4. Vor der Freigabe den verknüpften Build, die Commit-ID und die Pakete prüfen. Der Job **Sign and publish** der Umgebung `app-release` lädt dieselben drei Artefakte über ihre IDs, prüft sie erneut und signiert die Downloads ohne erneutes Kompilieren der App.
5. Die erste Installation erfolgt über das passende ZIP auf der [Release-Seite](https://github.com/sbWoW/PackPilot/releases/latest). Für automatische App-Updates muss die Release-Seite ohne Anmeldung erreichbar sein.

Der Release-Job signiert pro Plattform ein Manifest mit Version, Größe und SHA-256-Prüfsumme. Beim macOS-Update ist zusätzlich das `PackPilot.app.tar.gz` mit einer versionsgebundenen Tauri-Signatur versehen. Windows und Linux verwenden jeweils das portable ZIP.

Der Client liest das Manifest unter `releases/latest/download/<ziel>.json` und lädt das Update unter `releases/download/v<version>/<ziel>-<sha256>`. Die Ziele sind `windows-x86_64`, `darwin-aarch64` und `linux-x86_64`. Die Namen dieser Release-Dateien einschließlich der fehlenden Dateiendung der Updatearchive sind Teil des Client-Protokolls.

Falls ein Upload fehlschlägt, kann GitHub einen Release-Entwurf behalten. Den Entwurf und seine Assets vor einem erneuten Lauf prüfen. Beim erneuten Start nach Bereinigung des unvollständigen Entwurfs erzeugt der Workflow einen vollständigen Release-Satz.
