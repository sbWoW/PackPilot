use anyhow::{Context, Result};
use packpilot::{activate, download, endpoint, latest};
use std::fs;

#[test]
#[ignore = "Requires a fresh localhost invitation and a signed test release"]
fn activation_and_install() -> Result<()> {
    let url = std::env::var("PACKPILOT_TEST_INVITE")?;
    let (api, code) = url.split_once('#').context("Missing invitation")?;
    let origin = endpoint(api)?;
    anyhow::ensure!(origin.starts_with("http://127.0.0.1:"), "Local test only");
    let key = include_str!("../release.pub");
    assert!(latest(api, "invalid", key).is_err());
    let token = activate(api, code)?;
    assert!(activate(api, code).is_err());
    let r = latest(api, &token, key)?;
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("package.zip");
    fs::write(&path, download(api, &token, &r)?)?;
    let target = dir.path().join("destination");
    fs::create_dir(&target)?;
    let spec = &r.profile.spec;
    sb_addon_core::install(spec, &target, &path, &r.version)?;
    assert_eq!(sb_addon_core::inspect(spec, &target)?, Some(r.version));
    assert_eq!(
        packpilot::addons::scan(Some(&target), &r.profile, &r.addons).len(),
        r.addons.len()
    );
    Ok(())
}
