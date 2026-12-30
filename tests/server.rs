use anyhow::{Context, Result};
use packpilot::{activate, download, download_diagnostics, endpoint, latest, reports};
use std::fs;

#[test]
#[ignore = "Requires a fresh localhost invitation and a signed test release"]
fn activation_and_install() -> Result<()> {
    let url = std::env::var("PACKPILOT_TEST_INVITE")?;
    let (api, code) = url.split_once('#').context("Missing invitation")?;
    let origin = endpoint(api)?;
    anyhow::ensure!(origin.starts_with("http://127.0.0.1:"), "Local test only");
    let key = std::env::var("PACKPILOT_TEST_PUBLIC_KEY")
        .unwrap_or_else(|_| include_str!("../release.pub").to_owned());
    assert!(latest(api, "invalid", &key).is_err());
    let token = activate(api, code)?;
    assert!(activate(api, code).is_err());
    let r = latest(api, &token, &key)?;
    let dir = tempfile::tempdir()?;
    let root = dir.path().canonicalize()?;
    let path = root.join("package.zip");
    fs::write(&path, download(api, &token, &r)?)?;
    let target = root.join("Interface").join("AddOns");
    fs::create_dir_all(&target)?;
    let spec = &r.profile.spec;
    sb_addon_core::install(spec, &target, &path, &r.version)?;
    assert_eq!(
        sb_addon_core::inspect(spec, &target)?.as_deref(),
        Some(r.version.as_str())
    );
    assert_eq!(
        packpilot::addons::scan(Some(&target), &r.profile, &r.addons).len(),
        r.addons.len()
    );
    if let Some(info) = r.diagnostics {
        let archive = root.join("diagnostics.zip");
        fs::write(&archive, download_diagnostics(api, &token, &info)?)?;
        assert!(sb_addon_core::inspect_diagnostics(&info.spec, &target)?.is_none());
        sb_addon_core::install_diagnostics_guarded(
            &info.spec,
            &target,
            &archive,
            &info.version,
            || Ok(()),
        )?;
        assert!(
            sb_addon_core::inspect_diagnostics(&info.spec, &target)?.as_deref()
                == Some(info.version.as_str())
        );
        assert!(sb_addon_core::inspect(spec, &target)?.as_deref() == Some(r.version.as_str()));
        assert!(target.join(".packpilot").join("initial-1").is_dir());
        assert!(target
            .join(".packpilot-diagnostics")
            .join("initial-1")
            .is_dir());
        assert!(sb_addon_core::backup_version(spec, &target)?.is_none());

        let saved = root
            .join("WTF")
            .join("Account")
            .join("DemoAccount")
            .join("SavedVariables");
        fs::create_dir_all(&saved)?;
        let file = saved.join(format!("{}.lua", info.spec.modules[0]));
        fs::write(
            &file,
            format!(
                "{} = {{\n{}\n}}\n",
                info.variable,
                include_str!("fixtures/report.lua")
            ),
        )?;
        let collection = reports::Collection::read(api, &target, &info)?;
        let records = collection.summaries(&[]);
        assert_eq!(records.len(), 1);
        let preview = collection
            .find(&records[0].reference)
            .context("Missing fixture report")?;
        let receipt = reports::send(api, &token, &preview)?;
        assert!(receipt.bytes().all(|c| c.is_ascii_hexdigit()) && receipt.len() == 64);
        let confirmed = reports::Ack {
            scope: preview.scope,
            source: preview.source,
            reference: preview.reference,
            fingerprint: preview.fingerprint,
            receipt,
        };
        assert_eq!(collection.clear(&[confirmed], || Ok(())).len(), 1);
        assert!(reports::Collection::read(api, &target, &info)?
            .summaries(&[])
            .is_empty());
    }
    Ok(())
}
