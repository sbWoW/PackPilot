//! Tauri verifies and installs into a private sibling directory. APFS can
//! exchange the two bundles atomically, retaining the original for rollback.
use anyhow::{ensure, Context, Result};
use packpilot::app_release::{self, AppRelease, CURRENT};
use std::{
    env,
    ffi::CString,
    fs::{self, File},
    io::Write,
    os::unix::{ffi::OsStrExt, fs::DirBuilderExt},
    path::{Path, PathBuf},
    process::Command,
    thread::sleep,
    time::{Duration, Instant},
};
use tauri_plugin_updater::UpdaterExt;
const BUNDLE: &str = "PackPilot.app";
const BIN: &str = "Contents/MacOS/packpilot";
const MONITOR: &str = "--packpilot-monitor";
const CHECK: &str = "--packpilot-check-start";
const WAIT: Duration = Duration::from_secs(60);

fn root() -> Result<PathBuf> {
    let exe = env::current_exe()?.canonicalize()?;
    let dir = exe
        .ancestors()
        .nth(4)
        .context("Not an application bundle")?;
    ensure!(
        dir.join(BUNDLE).join(BIN) == exe,
        "Start the original PackPilot.app from a writable folder"
    );
    Ok(dir.into())
}
fn check_location(dir: &Path) -> Result<()> {
    ensure!(
        !dir.iter().any(|part| part == "AppTranslocation"),
        "Mac app translocated"
    );
    let path = CString::new(dir.as_os_str().as_bytes())?;
    // SAFETY: path owns a valid NUL-terminated string for the duration of access.
    ensure!(
        unsafe { libc::access(path.as_ptr(), libc::W_OK) } == 0,
        "Mac app folder not writable"
    );
    Ok(())
}

pub fn preflight() -> Result<()> {
    check_location(&root()?)
}

fn work(dir: &Path, version: &str) -> PathBuf {
    dir.join(format!(".packpilot-mac-{version}"))
}
fn exchange(a: &Path, b: &Path) -> Result<()> {
    for p in [a, b] {
        ensure!(
            p.symlink_metadata()?.is_dir(),
            "Expected a real application bundle"
        );
    }
    let a = CString::new(a.as_os_str().as_bytes())?;
    let b = CString::new(b.as_os_str().as_bytes())?;
    // SAFETY: both NUL-terminated paths remain live across this synchronous call.
    if unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), libc::RENAME_SWAP) } != 0 {
        return Err(std::io::Error::last_os_error()).context("Atomic bundle exchange failed");
    }
    Ok(())
}
fn signal(path: &Path) -> Result<()> {
    write!(File::create_new(path)?, "{}", std::process::id())?;
    Ok(())
}
fn launch(exe: &Path, arg: &str, signal_file: &Path) -> Result<()> {
    let mut child = Command::new(exe)
        .arg(arg)
        .current_dir(exe.parent().unwrap())
        .spawn()?;
    let expected = child.id().to_string();
    let start = Instant::now();
    loop {
        ensure!(
            child.try_wait()?.is_none(),
            "Application exited before startup"
        );
        if fs::read_to_string(signal_file).is_ok_and(|s| s == expected) {
            return Ok(());
        }
        if start.elapsed() >= WAIT {
            child.kill()?;
            child.wait()?;
            anyhow::bail!("Application startup timed out")
        }
        sleep(Duration::from_millis(100));
    }
}
pub fn start(
    handle: &tauri::AppHandle,
    r: &AppRelease,
    bytes: &[u8],
    envelope: &[u8],
) -> Result<()> {
    ensure!(
        app_release::verify(envelope, app_release::TARGET)? == *r && r.newer_than(CURRENT)?,
        "Invalid application update"
    );
    r.checked(bytes)?;
    let dir = root()?;
    check_location(&dir)?;
    let stage = work(&dir, &r.version);
    let next = stage.join(BUNDLE);
    let live = dir.join(BUNDLE);
    let url = r.url();
    let api = app_release::CHANNEL;
    let updater = handle
        .updater_builder()
        .endpoints(vec![
            format!("{api}/latest/download/{}.json", r.target).parse()?
        ])?
        .executable_path(next.join(BIN))
        .build()?;
    // No second HTTP request. The metadata and bytes were already fetched
    // from the public release channel and checked against the signed digest.
    let update = updater
        .restore_update(serde_json::json!({"version":r.version,"signature":r.signature,"url":url}))?
        .context("App is already current")?;
    update.verify(bytes)?;
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&stage)
        .context("Check folder permissions or rename the previous update attempt")?;
    fs::create_dir(&next)?;
    update.install(bytes)?;
    ensure!(
        next.join(BIN).symlink_metadata()?.is_file(),
        "Missing application binary"
    );
    let guard = File::create_new(stage.join("parent.lock"))?;
    guard.try_lock()?;
    File::create_new(stage.join("release.json"))?.write_all(envelope)?;
    exchange(&live, &next)?;
    if let Err(e) = launch(&next.join(BIN), MONITOR, &stage.join("ready")) {
        exchange(&live, &next)?;
        return Err(e);
    }
    // The monitor waits until the process and single-instance lock are gone.
    std::mem::forget(guard);
    Ok(())
}
fn monitor(stage: &Path) -> Result<()> {
    let dir = stage.parent().context("Missing app directory")?;
    let r = app_release::verify(
        &packpilot::read_manifest(&stage.join("release.json"))?,
        app_release::TARGET,
    )?;
    ensure!(
        work(dir, &r.version) == stage && r.newer_than(CURRENT)?,
        "Invalid app backup"
    );
    let guard = File::options()
        .read(true)
        .write(true)
        .open(stage.join("parent.lock"))?;
    ensure!(
        matches!(guard.try_lock(), Err(fs::TryLockError::WouldBlock)),
        "Missing update process"
    );
    signal(&stage.join("ready"))?;
    let start = Instant::now();
    while guard.try_lock().is_err() {
        ensure!(start.elapsed() < WAIT, "App did not exit");
        sleep(Duration::from_millis(100));
    }
    let live = dir.join(BUNDLE);
    let backup = stage.join(BUNDLE);
    if let Err(e) = launch(&live.join(BIN), CHECK, &stage.join("started")) {
        exchange(&live, &backup).context("Could not restore the previous app")?;
        Command::new(live.join(BIN)).current_dir(dir).spawn()?;
        return Err(e);
    }
    Ok(())
}
pub fn helper_mode() -> bool {
    if env::args_os().nth(1).is_none_or(|a| a != MONITOR) {
        return false;
    }
    if let Ok(stage) = root() {
        if let Err(e) = monitor(&stage) {
            if let Ok(mut f) = File::create_new(stage.join("failure.txt")) {
                let _ = write!(f, "{e:#}");
            }
        }
    }
    true
}
pub fn acknowledge() -> Result<()> {
    if env::args_os().nth(1).is_some_and(|a| a == CHECK) {
        let stage = work(&root()?, CURRENT);
        ensure!(stage.symlink_metadata()?.is_dir(), "Missing update folder");
        signal(&stage.join("started"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn update_location_explains_translocation_before_writing() -> Result<()> {
        let dir = tempfile::tempdir()?;
        check_location(dir.path())?;
        let location = dir
            .path()
            .join("AppTranslocation")
            .join("example")
            .join("d");
        assert_eq!(
            check_location(&location).unwrap_err().to_string(),
            "Mac app translocated"
        );
        assert!(!location.exists());
        Ok(())
    }

    #[test]
    fn bundle_exchange_and_rollback() -> Result<()> {
        let d = tempfile::tempdir()?;
        let a = d.path().join(BUNDLE);
        let b = work(d.path(), "0.4.0").join(BUNDLE);
        for (dir, data) in [(&a, "previous"), (&b, "candidate")] {
            fs::create_dir_all(dir.join("Contents/MacOS"))?;
            fs::write(dir.join(BIN), data)?;
        }
        exchange(&a, &b)?;
        assert_eq!(fs::read_to_string(a.join(BIN))?, "candidate");
        exchange(&a, &b)?;
        assert_eq!(fs::read_to_string(a.join(BIN))?, "previous");
        Ok(())
    }
}
