#!/usr/bin/env bash
# Run only within the Linux build's disposable D-Bus session.
set -euo pipefail
export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export PACKPILOT_SMOKE_VERSION="$(node -p 'require("./package.json").version')"
root=$(mktemp -d)
export HOME="$root" XDG_RUNTIME_DIR="$root/runtime" XDG_CONFIG_HOME="$root/config"
mkdir -m 700 "$XDG_RUNTIME_DIR"
printf 'temporary-test-only\n' | gnome-keyring-daemon --unlock --components=secrets >/dev/null
cargo test --release --locked --bin packpilot --features custom-protocol tests::linux_secret_service -- --ignored --exact
unzip -q out/PackPilot-Linux-x64.zip -d "$root"
cd "$root"
python3 - <<'PY'
from pathlib import Path
from subprocess import Popen
from time import sleep
from os import environ
version = environ["PACKPILOT_SMOKE_VERSION"]
stage = Path(".packpilot-update-" + version)
stage.mkdir(mode=0o700)
signal = stage / "started"
with Popen(["./PackPilot", "--packpilot-check-start"]) as app:
    try:
        for i in range(600):
            if app.poll() is not None:
                raise RuntimeError("The packaged app exited before reporting startup")
            if signal.is_file() and signal.read_text() == str(app.pid):
                print("Packaged Linux app acknowledged webview startup")
                break
            sleep(0.1)
        else:
            raise TimeoutError("The packaged app never reported startup")
    finally:
        if app.poll() is None:
            app.terminate()
PY
