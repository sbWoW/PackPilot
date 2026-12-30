use anyhow::{ensure, Context, Result};
use packpilot::addons::Profile;
use std::path::{Path, PathBuf};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

fn matches_process(name: &str, patterns: &[String]) -> bool {
    let lowercase = name.to_ascii_lowercase();
    let stem = lowercase.strip_suffix(".exe").unwrap_or(&lowercase);
    patterns.iter().any(|pattern| {
        let p = pattern.to_ascii_lowercase();
        p.strip_suffix('*')
            .map_or(stem == p, |prefix| stem.starts_with(prefix))
    })
}
pub fn running(profile: &Profile) -> Result<bool> {
    let mut system = System::new();
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    ensure!(
        system
            .process(sysinfo::get_current_pid().map_err(anyhow::Error::msg)?)
            .is_some(),
        "Cannot check running processes"
    );
    Ok(system
        .processes()
        .values()
        .any(|p| matches_process(&p.name().to_string_lossy(), &profile.processes)))
}
pub fn can_reload(profile: &Profile) -> bool {
    profile.store_game == "wow"
}
pub fn allow_install(profile: &Profile) -> Result<()> {
    if can_reload(profile) {
        Ok(())
    } else {
        closed(profile)
    }
}
pub fn closed(profile: &Profile) -> Result<()> {
    ensure!(!running(profile)?, "Game is running");
    Ok(())
}
pub fn addons(path: &Path, profile: &Profile) -> Result<PathBuf> {
    let selected = path.canonicalize().context("Select game directory")?;
    for i in (0..=profile.path.len()).rev() {
        let mut full = selected.clone();
        for part in &profile.path[i..] {
            full.push(part)
        }
        if !full.is_dir() {
            continue;
        }
        let full = full.canonicalize()?;
        let mut parts = full.components().rev();
        if profile.path.iter().rev().all(|expected| {
            parts
                .next()
                .is_some_and(|p| p.as_os_str().eq_ignore_ascii_case(expected.as_str()))
        }) {
            return Ok(full);
        }
    }
    anyhow::bail!("Select game directory")
}
pub fn detect(profile: &Profile) -> Option<PathBuf> {
    #[cfg(windows)]
    if profile.store_game == "wow" {
        return detect_wow(profile, registry_paths(), || standard_paths(profile));
    }
    standard_paths(profile)
}

#[cfg(windows)]
fn local_drive_path(path: &Path) -> bool {
    use std::path::{Component, Prefix};
    path.is_absolute()
        && matches!(path.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_)))
        && !path.components().any(|c| c == Component::ParentDir)
}

#[cfg(windows)]
fn registry_paths() -> Vec<PathBuf> {
    use std::ffi::OsString;
    use winreg::{enums::*, RegKey};

    let mut paths = Vec::new();
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        let root = RegKey::predef(hive);
        for view in [KEY_WOW64_32KEY, KEY_WOW64_64KEY] {
            for (key, value) in [
                (
                    r"SOFTWARE\Blizzard Entertainment\World of Warcraft",
                    "InstallPath",
                ),
                (
                    r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\World of Warcraft",
                    "InstallLocation",
                ),
            ] {
                let Ok(raw) = root
                    .open_subkey_with_flags(key, KEY_QUERY_VALUE | view)
                    .and_then(|k| k.get_value::<OsString, _>(value))
                else {
                    continue;
                };
                let path = PathBuf::from(raw);
                if local_drive_path(&path) && !paths.contains(&path) {
                    paths.push(path);
                }
            }
        }
    }
    paths
}

#[cfg(any(windows, test))]
fn detect_wow(
    profile: &Profile,
    paths: impl IntoIterator<Item = PathBuf>,
    fallback: impl FnOnce() -> Option<PathBuf>,
) -> Option<PathBuf> {
    let mut found = None;
    for path in paths {
        let target = addons(&path, profile).ok().or_else(|| {
            // Battle.net can point at a different edition in the same install root.
            let name = path.file_name()?.to_str()?;
            if name.starts_with('_') && name.ends_with('_') {
                addons(path.parent()?, profile).ok()
            } else {
                None
            }
        });
        let Some(target) = target else {
            continue;
        };
        if found.as_ref().is_some_and(|previous| previous != &target) {
            return None; // Leave the choice to the user on conflicting installations.
        }
        found = Some(target);
    }
    found.or_else(fallback)
}

fn standard_paths(profile: &Profile) -> Option<PathBuf> {
    let mut roots = vec![PathBuf::from("/Applications")];
    if let Some(home) = std::env::var_os("HOME") {
        roots.push(PathBuf::from(home).join("Applications"))
    }
    for key in ["ProgramFiles(x86)", "ProgramFiles", "ProgramW6432"] {
        if let Some(base) = std::env::var_os(key) {
            roots.push(PathBuf::from(base))
        }
    }
    #[cfg(windows)]
    for drive in ['C', 'D', 'E', 'F', 'G'] {
        roots.push(format!("{drive}:/Games").into());
        roots.push(format!("{drive}:/").into());
    }
    roots
        .iter()
        .find_map(|p| addons(&p.join(&profile.directory), profile).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn registry_candidates_use_absolute_drive_paths() {
        assert!(local_drive_path(Path::new(r"Z:\Custom Games\Example")));
        for path in [
            r"Z:Example",
            r"Z:\Games\..\Example",
            r"\\example\share",
            r"\\.\example",
            r"\Games",
            "",
        ] {
            assert!(!local_drive_path(Path::new(path)));
        }
        assert!(registry_paths().iter().all(|p| local_drive_path(p)));
    }

    fn wow_profile() -> Profile {
        let example: serde_json::Value =
            serde_json::from_str(include_str!("../docs/example/project.json")).unwrap();
        let mut profile: Profile = serde_json::from_value(example["profile"].clone()).unwrap();
        profile.store_game = "wow".into();
        profile.path.insert(0, "_forever_".into());
        profile
    }

    #[test]
    fn registry_root_and_edition_paths_resolve_only_the_requested_game() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("_Custom Games_");
        let profile = wow_profile();
        let target = root.join("_forever_/Interface/AddOns");
        let retail = root.join("_retail_");
        std::fs::create_dir_all(retail.join("Interface/AddOns"))?;
        assert_eq!(detect_wow(&profile, [retail.clone()], || None), None);
        std::fs::create_dir_all(&target)?;
        for path in [
            root.clone(),
            root.join("_forever_"),
            retail,
            root.join("_classic_"),
        ] {
            assert_eq!(
                detect_wow(&profile, [path], || None),
                Some(target.canonicalize()?)
            );
        }
        Ok(())
    }

    #[test]
    fn registry_skips_stale_entries_and_does_not_guess_between_installs() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let profile = wow_profile();
        let stale = dir.path().join("missing");
        let a = dir.path().join("a");
        let b = dir.path().join("b");
        for root in [&a, &b] {
            std::fs::create_dir_all(root.join("_forever_/Interface/AddOns"))?;
        }
        let target = a.join("_forever_/Interface/AddOns").canonicalize()?;
        assert_eq!(
            detect_wow(&profile, [stale.clone()], || Some(target.clone())),
            Some(target.clone())
        );
        assert_eq!(
            detect_wow(&profile, [stale, a.clone(), a.join("_forever_")], || None),
            Some(target.clone())
        );
        assert_eq!(detect_wow(&profile, [a, b], || Some(target)), None);
        Ok(())
    }

    #[test]
    fn exact_and_prefix() {
        let names = ["Example".to_string(), "Sample-Game*".to_string()];
        assert!(super::matches_process("example.EXE", &names));
        assert!(super::matches_process("sample-game-32", &names));
        assert!(!super::matches_process("exampleupdater", &names));
    }
}
