//! The staged copy runs before Tauri's single-instance check. Both processes
//! derive the installation directory from their own executable, never argv.
#![cfg_attr(target_os = "macos", allow(dead_code))]

use anyhow::{bail, ensure, Context, Result};
use semver::Version;
use std::{
    env,
    fs::{self, File},
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command},
    thread::sleep,
    time::{Duration, Instant},
};

const LINUX: bool = cfg!(target_os = "linux");
const EXE: &str = if LINUX { "PackPilot" } else { "PackPilot.exe" };
const DLL: &str = "WebView2Loader.dll";
const HELPER: &str = if LINUX { "apply" } else { "apply.exe" };
const BINARIES: &[&str] = if LINUX { &[EXE] } else { &[EXE, DLL] };
const FILES: &[&str] = if LINUX {
    &[EXE, "START.txt", "LICENSE.txt"]
} else {
    &[EXE, DLL, "START.txt", "LICENSE.txt"]
};
const APPLY: &str = "--packpilot-apply";
const CHECK: &str = "--packpilot-check-start";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const LIMIT: u64 = 64 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(100);

fn stage_path(root: &Path, version: &str) -> PathBuf {
    root.join(format!(".packpilot-update-{version}"))
}

fn plain(path: &Path, directory: bool) -> Result<()> {
    let m = path
        .symlink_metadata()
        .with_context(|| path.display().to_string())?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        ensure!(m.file_attributes() & 0x400 == 0, "Unexpected reparse point");
    }
    ensure!(
        if directory { m.is_dir() } else { m.is_file() },
        "Unexpected link or file type at {}",
        path.display()
    );
    Ok(())
}

fn layout(exe: &Path, name: &str) -> Result<PathBuf> {
    ensure!(
        exe.file_name().is_some_and(|s| s == name),
        "Expected portable {name}"
    );
    let dir = exe.parent().context("Missing portable directory")?;
    plain(dir, true)?;
    plain(exe, false)?;
    if !LINUX {
        plain(&dir.join(DLL), false)?;
    }
    Ok(dir.to_owned())
}

fn read(path: &Path, limit: u64) -> Result<Vec<u8>> {
    plain(path, false)?;
    let mut bytes = Vec::new();
    File::open(path)?.take(limit + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= limit, "Oversized update file");
    Ok(bytes)
}

fn create(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut f = File::create_new(path)?;
    f.write_all(bytes)?;
    #[cfg(target_os = "linux")]
    if path.file_name().is_some_and(|s| s == EXE || s == HELPER) {
        use std::os::unix::fs::PermissionsExt;
        f.set_permissions(fs::Permissions::from_mode(0o700))?;
    }
    f.sync_all()?;
    Ok(())
}

fn verify(bytes: &[u8], envelope: &[u8]) -> Result<String> {
    let release = packpilot::app_release::verify(envelope, packpilot::app_release::TARGET)?;
    ensure!(
        Version::parse(&release.version)?
            .cmp_precedence(&Version::parse(VERSION)?)
            .is_gt(),
        "Expected a newer updater"
    );
    release.checked(bytes)?;
    Ok(release.version)
}

fn extract(bytes: &[u8], next: &Path) -> Result<Vec<(&'static str, String)>> {
    let mut expected = Vec::new();
    // Check the classic directory count too: ZipArchive collapses duplicate names.
    let end = bytes.last_chunk::<22>().context("Truncated ZIP")?;
    ensure!(
        end[..8] == *b"PK\x05\x06\0\0\0\0"
            && end[8..10] == (FILES.len() as u16).to_le_bytes()
            && end[10..12] == end[8..10]
            && end[20..] == [0, 0],
        "Unexpected portable ZIP entry count"
    );
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;
    ensure!(
        zip.len() == FILES.len() && zip.offset() == 0 && !zip.has_overlapping_files()?,
        "Invalid portable ZIP"
    );
    for &name in FILES {
        let entry = zip.by_name(name)?;
        let size = entry.size();
        ensure!(
            entry.name_raw() == name.as_bytes()
                && !entry.encrypted()
                && matches!(
                    entry.unix_mode().unwrap_or_default() & 0o170000,
                    0 | 0o100000
                )
                && (1..=LIMIT).contains(&size),
            "Invalid portable file {name}"
        );
        if BINARIES.contains(&name) {
            let mut data = Vec::new();
            entry.take(size + 1).read_to_end(&mut data)?;
            ensure!(data.len() as u64 == size, "Invalid ZIP size");
            expected.push((name, packpilot::digest(&data)));
            create(&next.join(name), &data)?;
        }
    }
    Ok(expected)
}

fn signal(path: &Path) -> Result<()> {
    create(path, std::process::id().to_string().as_bytes())
}

fn await_signal(child: &mut Child, path: &Path) -> Result<()> {
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            bail!("Updater exited before startup ({status})");
        }
        if read(path, 16).is_ok_and(|bytes| bytes == child.id().to_string().as_bytes()) {
            return Ok(());
        }
        if started.elapsed() >= TIMEOUT {
            // Only the child we just launched can be stopped here.
            child.kill()?;
            child.wait()?;
            bail!("Updater startup timed out");
        }
        sleep(POLL);
    }
}

pub fn start(bytes: &[u8], envelope: &[u8]) -> Result<()> {
    let version = verify(bytes, envelope)?;
    let root = layout(&env::current_exe()?, EXE)?;
    let stage = stage_path(&root, &version);
    let builder = fs::DirBuilder::new();
    #[cfg(target_os = "linux")]
    let builder = {
        use std::os::unix::fs::DirBuilderExt;
        let mut builder = builder;
        builder.mode(0o700);
        builder
    };
    builder.create(&stage).with_context(|| {
        format!(
            "Cannot create {}. Check write access or rename the previous attempt to retry.",
            stage.display()
        )
    })?;
    let guard = File::create_new(stage.join("parent.lock"))?;
    guard.try_lock()?;
    create(&stage.join("release.json"), envelope)?;
    create(&stage.join("package.zip"), bytes)?;
    if !LINUX {
        create(&stage.join(DLL), &read(&root.join(DLL), LIMIT)?)?;
    }
    let helper = stage.join(HELPER);
    create(&helper, &read(&root.join(EXE), LIMIT)?)?;
    let mut child = Command::new(helper)
        .arg(APPLY)
        .current_dir(&stage)
        .spawn()?;
    if let Err(e) = await_signal(&mut child, &stage.join("ready")) {
        if let Ok(reason) = read(&stage.join("failure.txt"), 4096) {
            return Err(e.context(String::from_utf8_lossy(&reason).into_owned()));
        }
        return Err(e);
    }
    // A failed handoff must release the lock without authorizing the swap.
    File::create_new(stage.join("proceed"))?;
    // Keep this lock until the OS tears down the old process, including Tauri.
    std::mem::forget(guard);
    Ok(())
}

fn move_file(from: &Path, to: &Path) -> Result<()> {
    plain(from, false)?;
    ensure!(
        matches!(to.symlink_metadata(), Err(e) if e.kind() == std::io::ErrorKind::NotFound),
        "Occupied destination {}",
        to.display()
    );
    // Windows can briefly retain an image mapping after the process exits.
    let started = Instant::now();
    loop {
        match fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(e)
                if cfg!(windows)
                    && matches!(e.raw_os_error(), Some(5 | 32))
                    && started.elapsed() < Duration::from_secs(5) =>
            {
                sleep(POLL)
            }
            Err(e) => {
                return Err(e)
                    .with_context(|| format!("Moving {} to {}", from.display(), to.display()))
            }
        }
    }
}

// Remove the EXE from service first and put it back last in either direction.
// On failure reverse exactly the moves that succeeded, preserving both versions.
fn swap(root: &Path, stage: &Path, launch: impl FnOnce() -> Result<()>) -> Result<()> {
    let before = stage.join("before");
    let next = stage.join("next");
    plain(&before, true)?;
    plain(&next, true)?;
    let moves: Vec<_> = BINARIES
        .iter()
        .map(|name| (root.join(name), before.join(name)))
        .chain(
            BINARIES
                .iter()
                .rev()
                .map(|name| (next.join(name), root.join(name))),
        )
        .collect();
    let mut done = 0;
    let result = moves
        .iter()
        .try_for_each(|(from, to)| {
            move_file(from, to)?;
            done += 1;
            Ok(())
        })
        .and_then(|()| launch());
    if let Err(error) = &result {
        for (from, to) in moves[..done].iter().rev() {
            move_file(to, from).with_context(|| format!("Rollback interrupted after {error:#}"))?;
        }
    }
    result
}

fn same_install(root: &Path, stage: &Path) -> Result<()> {
    plain(root, true)?;
    plain(stage, true)?;
    for &name in BINARIES {
        let copy = if name == EXE { HELPER } else { name };
        ensure!(
            read(&root.join(name), LIMIT)? == read(&stage.join(copy), LIMIT)?,
            "Portable installation changed"
        );
    }
    Ok(())
}

fn apply(stage: &Path) -> Result<()> {
    let root = stage.parent().context("Missing installation directory")?;
    let bytes = read(&stage.join("package.zip"), LIMIT)?;
    let version = verify(&bytes, &read(&stage.join("release.json"), 128 * 1024)?)?;
    ensure!(
        stage == stage_path(root, &version),
        "Wrong helper directory"
    );
    same_install(root, stage)?;
    let lock = stage.join("parent.lock");
    plain(&lock, false)?;
    let guard = File::options().read(true).write(true).open(lock)?;
    ensure!(
        matches!(guard.try_lock(), Err(fs::TryLockError::WouldBlock)),
        "Missing parent process"
    );
    fs::create_dir(stage.join("before"))?;
    let next = stage.join("next");
    fs::create_dir(&next)?;
    let expected = extract(&bytes, &next)?;
    signal(&stage.join("ready"))?;
    let started = Instant::now();
    while guard.try_lock().is_err() {
        ensure!(started.elapsed() < TIMEOUT, "Updater did not exit");
        sleep(POLL);
    }
    plain(&stage.join("proceed"), false)?;
    same_install(root, stage)?;
    let result = swap(root, stage, || {
        for (name, hash) in expected {
            ensure!(
                packpilot::digest(&read(&root.join(name), LIMIT)?) == hash,
                "Staged {name} changed"
            );
        }
        let mut child = Command::new(root.join(EXE))
            .arg(CHECK)
            .current_dir(root)
            .spawn()?;
        await_signal(&mut child, &stage.join("started"))
    });
    if result.is_err() && same_install(root, stage).is_ok() {
        Command::new(root.join(EXE)).current_dir(root).spawn()?;
    }
    result
}

pub fn helper_mode() -> bool {
    if env::args_os().nth(1).is_none_or(|arg| arg != APPLY) {
        return false;
    }
    if let Ok(stage) = env::current_exe()
        .context("Missing helper")
        .and_then(|exe| layout(&exe, HELPER))
    {
        if let Err(e) = apply(&stage) {
            let _ = create(&stage.join("failure.txt"), format!("{e:#}").as_bytes());
        }
    }
    true
}

/// Called only after the new webview has initialized. The version in the path
/// and the child's PID in the file bind the response to this launch.
pub fn acknowledge() -> Result<()> {
    if env::args_os().nth(1).is_some_and(|arg| arg == CHECK) {
        let root = layout(&env::current_exe()?, EXE)?;
        let stage = stage_path(&root, VERSION);
        plain(&stage, true)?;
        signal(&stage.join("started"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use zip::{write::SimpleFileOptions, ZipWriter};

    fn package(names: &[&str]) -> Result<Vec<u8>> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for &name in names {
            zip.start_file(name, SimpleFileOptions::default())?;
            zip.write_all(format!("new {name}").as_bytes())?;
        }
        Ok(zip.finish()?.into_inner())
    }

    fn fixture(root: &Path) -> Result<PathBuf> {
        let stage = stage_path(root, "1.2.3");
        fs::create_dir(&stage)?;
        fs::create_dir(stage.join("before"))?;
        fs::create_dir(stage.join("next"))?;
        for name in FILES.iter().copied().chain(["latest.json"]) {
            create(&root.join(name), format!("old {name}").as_bytes())?;
        }
        Ok(stage)
    }

    #[test]
    fn keeps_originals_and_leaves_addon_package_alone() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let stage = fixture(root)?;
        let bytes = package(FILES)?;
        let expected = extract(&bytes, &stage.join("next"))?;
        assert_eq!(expected.len(), BINARIES.len());
        swap(root, &stage, || Ok(()))?;
        for &name in BINARIES {
            assert_eq!(fs::read_to_string(root.join(name))?, format!("new {name}"));
            assert_eq!(
                fs::read_to_string(stage.join("before").join(name))?,
                format!("old {name}")
            );
        }
        for name in ["START.txt", "LICENSE.txt", "latest.json"] {
            assert_eq!(fs::read_to_string(root.join(name))?, format!("old {name}"));
        }
        assert!(fs::create_dir(&stage).is_err());
        Ok(())
    }

    #[test]
    fn failed_move_or_start_restores_both_files() -> Result<()> {
        for complete in [false, true] {
            let temp = tempfile::tempdir()?;
            let root = temp.path();
            let stage = fixture(root)?;
            let next = stage.join("next");
            create(&next.join(DLL), b"new loader")?;
            if complete {
                create(&next.join(EXE), b"new app")?;
            }
            let mut launched = false;
            assert!(swap(root, &stage, || {
                launched = true;
                bail!("No startup acknowledgement")
            })
            .is_err());
            assert_eq!(launched, complete);
            for &name in BINARIES {
                assert_eq!(fs::read_to_string(root.join(name))?, format!("old {name}"));
            }
            assert_eq!(fs::read(next.join(DLL))?, b"new loader");
        }
        Ok(())
    }

    #[test]
    fn parent_lock_and_startup_handshake() -> Result<()> {
        // Run this same test in a child to exercise a real cross-process
        // lock and the PID-bound readiness signal without launching Tauri.
        if env::var_os("PACKPILOT_TEST_HANDOFF").is_some() {
            let guard = File::options().read(true).write(true).open("parent.lock")?;
            ensure!(matches!(
                guard.try_lock(),
                Err(fs::TryLockError::WouldBlock)
            ));
            signal(Path::new("ready"))?;
            guard.lock()?;
            return Ok(());
        }
        let temp = tempfile::tempdir()?;
        let guard = File::create_new(temp.path().join("parent.lock"))?;
        guard.try_lock()?;
        let mut child = Command::new(env::current_exe()?)
            .args([
                "--exact",
                "portable::tests::parent_lock_and_startup_handshake",
            ])
            .env("PACKPILOT_TEST_HANDOFF", "1")
            .current_dir(temp.path())
            .spawn()?;
        await_signal(&mut child, &temp.path().join("ready"))?;
        drop(guard);
        assert!(child.wait()?.success());
        Ok(())
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    #[ignore = "Needs the built Windows portable ZIP"]
    fn real_windows_package() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let bytes = fs::read("out/PackPilot-Windows-x64.zip")?;
        let expected = extract(&bytes, temp.path())?;
        assert_eq!(expected.len(), BINARIES.len());
        for (file, hash) in expected {
            let bin = fs::read(temp.path().join(file))?;
            assert!(bin.starts_with(b"MZ"));
            assert_eq!(hash, packpilot::digest(&bin));
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "Needs the built Linux portable ZIP"]
    fn real_linux_package() -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let temp = tempfile::tempdir()?;
        let bytes = fs::read("out/PackPilot-Linux-x64.zip")?;
        let mut zip = zip::ZipArchive::new(Cursor::new(&bytes))?;
        assert_ne!(zip.by_name(EXE)?.unix_mode().unwrap_or_default() & 0o100, 0);
        let expected = extract(&bytes, temp.path())?;
        let exe = temp.path().join(EXE);
        let bin = fs::read(&exe)?;
        assert!(bin.starts_with(b"\x7fELF\x02\x01"));
        assert_eq!(&bin[18..20], &[62, 0]);
        assert_eq!(expected, vec![(EXE, packpilot::digest(&bin))]);
        assert_eq!(exe.metadata()?.permissions().mode() & 0o777, 0o700);
        let helper = temp.path().join(HELPER);
        create(&helper, &bin)?;
        assert_eq!(helper.metadata()?.permissions().mode() & 0o777, 0o700);
        Ok(())
    }

    #[test]
    fn refuses_unexpected_archives_and_layouts() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let stage = fixture(root)?;
        assert_eq!(layout(&root.join(EXE), EXE)?, root);
        assert!(layout(&root.join(EXE), HELPER).is_err());
        assert!(apply(&stage).is_err());
        for names in [
            vec![EXE, DLL, "START.txt"],
            vec!["../evil.exe", DLL, "START.txt", "LICENSE.txt"],
            vec![EXE, DLL, "START.txt", "LICENSE.txt", "latest.json"],
        ] {
            assert!(extract(&package(&names)?, &stage.join("next")).is_err());
        }
        assert!(!stage.join("evil.exe").exists());
        Ok(())
    }
}
