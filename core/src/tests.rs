use super::*;
use std::io::Write;
use tempfile::TempDir;
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};

fn fixture() -> TempDir {
    tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap()
}

fn spec() -> Spec {
    Spec {
        modules: ["Sample", "Sample_Extras", "Sample_Empty"]
            .map(str::to_owned)
            .into(),
        interface: "4500".into(),
        marker: "X-Sample".into(),
        libraries: vec!["Components/Helpers.xml".into()],
        scripts: vec!["Components/Helpers.lua".into()],
    }
}

fn deploy(spec: &Spec, root: &Path, version: &str) -> Result<()> {
    for name in &spec.modules {
        let path = root.join(name);
        fs::create_dir_all(&path)?;
        let mut toc = format!(
            "## Interface: {}\r\n## {}: 1\r\n## Version: {version}\r\n",
            spec.interface, spec.marker
        );
        if name == &spec.modules[0] {
            for file in spec.libraries.iter().chain(&spec.scripts) {
                let file = path.join(file);
                fs::create_dir_all(file.parent().unwrap())?;
                fs::write(file, "library")?;
            }
            for file in &spec.libraries {
                toc.push_str(&format!("{}\n", file.replace('/', "\\")));
            }
        }
        if name != "Sample_Empty" {
            toc.push_str("Init.lua\n");
            fs::write(path.join("Init.lua"), version)?;
        }
        fs::write(path.join(format!("{name}.toc")), toc)?;
    }
    Ok(())
}

fn journal(txn: &Path, spec: &Spec, from: Option<&str>, to: &str) -> Result<()> {
    let body = serde_json::json!({"spec": spec, "from": from, "to": to});
    fs::write(txn.join("journal.json"), serde_json::to_vec(&body)?)?;
    Ok(())
}

#[test]
fn round_trip_restores_exact_modules_and_keeps_neighbors() -> Result<()> {
    let source = fixture();
    let spec = spec();
    let dest = fixture();
    let root = dest.path();
    for dir in [source.path(), root] {
        for name in ["!Sample_Dev", "ForeignAddon"] {
            fs::create_dir(dir.join(name))?;
            fs::write(dir.join(name).join("sentinel"), "unchanged")?;
        }
    }
    assert_eq!(inspect(&spec, root)?, None);
    let zip = source.path().join("release.zip");
    deploy(&spec, source.path(), "main 1234567")?;
    let version = pack(&spec, source.path(), &zip)?;
    let archive = ZipArchive::new(fs::File::open(&zip)?)?;
    assert!(archive.file_names().all(|s| s.starts_with("Sample")));
    assert!(install(&spec, root, &zip, "other").is_err());
    assert_eq!(inspect(&spec, root)?, None);
    install(&spec, root, &zip, &version)?;
    assert_eq!(backup_version(&spec, root)?, None);
    assert_eq!(inspect(&spec, root)?.as_ref(), Some(&version));
    fs::write(root.join("Sample/Local.lua"), "original")?;
    fs::create_dir(root.join("Sample/Empty"))?;
    let second = source.path().join("next.zip");
    deploy(&spec, source.path(), "branch/new 2345678")?;
    let next = pack(&spec, source.path(), &second)?;
    install(&spec, root, &second, &next)?;
    assert_eq!(inspect(&spec, root)?.as_ref(), Some(&next));
    assert_eq!(backup_version(&spec, root)?.as_ref(), Some(&version));
    assert!(!root.join("Sample/Local.lua").exists());
    restore(&spec, root)?;
    assert_eq!(inspect(&spec, root)?, Some(version));
    assert!(root.join("Sample/Empty").is_dir());
    assert_eq!(
        fs::read_to_string(root.join("Sample/Local.lua"))?,
        "original"
    );
    assert_eq!(backup_version(&spec, root)?, Some(next));
    for name in ["!Sample_Dev", "ForeignAddon"] {
        assert_eq!(
            fs::read_to_string(root.join(name).join("sentinel"))?,
            "unchanged"
        );
    }
    Ok(())
}

#[test]
fn incomplete_mixed_foreign_and_unstamped_are_rejected() -> Result<()> {
    let spec = spec();
    let dest = fixture();
    let root = dest.path();
    deploy(&spec, root, "first")?;
    let path = root.join("Sample_Extras/Sample_Extras.toc");
    let toc = fs::read_to_string(&path)?;
    for invalid in [
        toc.replace("Sample: 1", "Sample: 0"),
        toc.replace("4500", "4501"),
        toc.replace("first", "@project-version@"),
        toc.replace("first", "second"),
        toc.replace("Init.lua", r"..\Sample\Init.lua"),
        toc.replace("Init.lua", "Missing.lua"),
    ] {
        fs::write(&path, invalid)?;
        assert!(inspect(&spec, root).is_err());
    }
    fs::write(path, toc)?;
    let script = root.join("Sample").join(&spec.scripts[0]);
    fs::rename(&script, root.join("hold"))?;
    assert!(inspect(&spec, root).is_err());
    fs::rename(root.join("hold"), script)?;
    fs::rename(root.join("Sample_Empty"), root.join("aside"))?;
    assert!(inspect(&spec, root).is_err());
    assert!(pack(&spec, root, &root.join("invalid.zip")).is_err());
    Ok(())
}

#[test]
fn interrupted_upgrade_recovers_both_rename_boundaries() -> Result<()> {
    let spec = spec();
    let dest = fixture();
    let root = dest.path();
    deploy(&spec, root, "old")?;
    let txn = root.join(".packpilot/pending");
    let before = txn.join("before");
    let after = txn.join("after");
    deploy(&spec, &after, "new")?;
    fs::create_dir(&before)?;
    journal(&txn, &spec, Some("old"), "new")?;
    for name in &spec.modules[..2] {
        fs::rename(root.join(name), before.join(name))?;
    }
    fs::rename(after.join(&spec.modules[0]), root.join(&spec.modules[0]))?;
    assert!(pending(root));
    assert!(inspect(&spec, root).is_err());
    let mut different = spec.clone();
    different.libraries.clear();
    assert!(recover(&different, root).is_err());
    assert!(pending(root));
    assert_eq!(fs::read_to_string(root.join("Sample/Init.lua"))?, "new");
    assert_eq!(fs::read_to_string(before.join("Sample/Init.lua"))?, "old");
    recover(&spec, root)?;
    recover(&spec, root)?;
    assert!(!pending(root));
    assert_eq!(inspect(&spec, root)?.as_deref(), Some("old"));
    Ok(())
}

#[test]
fn interrupted_first_install_does_not_move_foreign_files() -> Result<()> {
    let spec = spec();
    let dest = fixture();
    let root = dest.path();
    let txn = root.join(".packpilot/pending");
    let after = txn.join("after");
    deploy(&spec, &after, "new")?;
    fs::create_dir(txn.join("before"))?;
    journal(&txn, &spec, None, "new")?;
    fs::rename(after.join("Sample"), root.join("Sample"))?;
    let foreign = root.join("Sample_Extras");
    fs::create_dir(&foreign)?;
    assert!(recover(&spec, root).is_err());
    assert!(root.join("Sample").is_dir());
    fs::rename(foreign, root.join("aside"))?;
    recover(&spec, root)?;
    assert_eq!(inspect(&spec, root)?, None);
    Ok(())
}

#[test]
fn distinct_specs_keep_independent_backups() -> Result<()> {
    let source = fixture();
    let dest = fixture();
    let root = dest.path();
    let first = spec();
    let second = Spec {
        modules: vec!["SecondSample".into()],
        interface: "6700".into(),
        marker: "X-SecondSample".into(),
        libraries: Vec::new(),
        scripts: Vec::new(),
    };
    for (spec, first_version, second_version) in [
        (&first, "first-1", "first-2"),
        (&second, "second-1", "second-2"),
    ] {
        deploy(spec, root, first_version)?;
        deploy(spec, source.path(), second_version)?;
        let package = source.path().join(format!("{second_version}.zip"));
        pack(spec, source.path(), &package)?;
        assert_eq!(inspect(spec, root)?.as_deref(), Some(first_version));
        install(spec, root, &package, second_version)?;
    }
    assert_eq!(backup_version(&first, root)?.as_deref(), Some("first-1"));
    assert_eq!(backup_version(&second, root)?.as_deref(), Some("second-1"));
    restore(&first, root)?;
    assert_eq!(inspect(&first, root)?.as_deref(), Some("first-1"));
    assert_eq!(inspect(&second, root)?.as_deref(), Some("second-2"));
    assert_eq!(backup_version(&second, root)?.as_deref(), Some("second-1"));
    Ok(())
}

#[test]
fn specification_rejects_unsafe_and_ambiguous_names() -> Result<()> {
    let valid = spec();
    valid.validate()?;
    for modules in [
        vec![],
        vec!["..".into()],
        vec!["Nested/Module".into()],
        vec![r"Nested\Module".into()],
        vec![".PackPilot".into()],
        vec!["Sample".into(), "sample".into()],
    ] {
        let spec = Spec {
            modules,
            ..valid.clone()
        };
        assert!(spec.validate().is_err(), "{spec:?}");
    }
    for marker in ["", "## X-Sample", "X-Sample:", "Interface", "Version"] {
        let spec = Spec {
            marker: marker.into(),
            ..valid.clone()
        };
        assert!(spec.validate().is_err(), "{spec:?}");
    }
    for path in ["../Helper.lua", "/Helper.lua", "NUL/Helper.lua"] {
        let spec = Spec {
            scripts: vec![path.into()],
            ..valid.clone()
        };
        assert!(spec.validate().is_err(), "{spec:?}");
    }
    Ok(())
}

#[test]
fn refuses_unsafe_archive_paths_links_and_sizes() -> Result<()> {
    let source = fixture();
    let root = source.path();
    let spec = spec();
    for (i, name) in [
        "Sample/../outside.lua",
        "Sample/COM1.lua",
        "Sample/Other:stream.lua",
        "Sample/C:\\path.lua",
        "Sample//file.lua",
        "Sample/tool.exe",
        "!Sample_Dev/dev.lua",
        "Sample/symlink.lua",
        "Sample/FILE0.lua",
    ]
    .iter()
    .enumerate()
    {
        let path = root.join(format!("bad-{i}.zip"));
        let out = root.join(i.to_string());
        fs::create_dir(&out)?;
        let mut archive = ZipWriter::new(fs::File::create_new(&path)?);
        let options = SimpleFileOptions::default();
        for j in 0..spec.modules.len() {
            archive.start_file(format!("Sample/file{j}.lua"), options)?;
            archive.write_all(b"sample")?;
        }
        if name.contains("symlink") {
            archive.add_symlink(*name, "target", options)?;
        } else {
            archive.start_file(*name, options)?;
        }
        archive.finish()?;
        assert!(archive::unpack(&spec, &path, &out).is_err(), "{name}");
        assert!(!out.join("outside.lua").exists());
    }
    let mut files = Inventory::default();
    assert!(files.record("huge", FILE_LIMIT + 1).is_err());
    for i in 0..4 {
        files.record(&i.to_string(), FILE_LIMIT)?;
    }
    assert!(files.record("extra", 1).is_err());
    Ok(())
}

#[cfg(unix)]
#[test]
fn rejects_symlinked_modules_and_state() -> Result<()> {
    use std::os::unix::fs::symlink;
    let spec = spec();
    let dest = fixture();
    let external = fixture();
    let root = dest.path();
    deploy(&spec, external.path(), "first")?;
    symlink(external.path().join("Sample"), root.join("Sample"))?;
    assert!(inspect(&spec, root).is_err());
    symlink(external.path(), root.join(".packpilot"))?;
    assert!(recover(&spec, root).is_err());
    assert!(!external.path().join("lock").exists());
    Ok(())
}

#[test]
fn refuses_to_overwrite_an_unmarked_addon() -> Result<()> {
    let source = fixture();
    let spec = spec();
    let dest = fixture();
    let root = dest.path();
    deploy(&spec, root, "first")?;
    let toc = root.join("Sample_Extras/Sample_Extras.toc");
    fs::write(&toc, "## Title: unrelated")?;
    deploy(&spec, source.path(), "second")?;
    let zip = source.path().join("release.zip");
    pack(&spec, source.path(), &zip)?;
    assert!(install(&spec, root, &zip, "second").is_err());
    assert_eq!(fs::read_to_string(toc)?, "## Title: unrelated");
    assert_eq!(fs::read_to_string(root.join("Sample/Init.lua"))?, "first");
    assert!(!pending(root));
    assert_eq!(backup_version(&spec, root)?, None);
    Ok(())
}

#[test]
fn exclusive_writer_lock() -> Result<()> {
    let spec = spec();
    let dest = fixture();
    let dir = dest.path().join(".packpilot");
    fs::create_dir(&dir)?;
    let writer = fs::File::create_new(dir.join("lock"))?;
    writer.try_lock()?;
    assert!(recover(&spec, dest.path()).is_err());
    drop(writer);
    recover(&spec, dest.path())?;
    Ok(())
}

#[test]
fn game_started_during_staging_preserves_current_version() -> Result<()> {
    let source = fixture();
    let spec = spec();
    let dest = fixture();
    deploy(&spec, source.path(), "next")?;
    deploy(&spec, dest.path(), "current")?;
    let zip = source.path().join("release.zip");
    pack(&spec, source.path(), &zip)?;
    let err =
        install_guarded(&spec, dest.path(), &zip, "next", || bail!("game running")).unwrap_err();
    assert_eq!(err.to_string(), "game running");
    assert_eq!(inspect(&spec, dest.path())?.as_deref(), Some("current"));
    assert!(!pending(dest.path()));
    assert_eq!(backup_version(&spec, dest.path())?, None);
    Ok(())
}
