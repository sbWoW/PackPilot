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
    #[test]
    fn exact_and_prefix() {
        let names = ["Example".to_string(), "Sample-Game*".to_string()];
        assert!(super::matches_process("example.EXE", &names));
        assert!(super::matches_process("sample-game-32", &names));
        assert!(!super::matches_process("exampleupdater", &names));
    }
}
