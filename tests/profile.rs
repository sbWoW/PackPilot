use anyhow::Result;
use base64::{engine::general_purpose::STANDARD, Engine};
use ed25519_dalek::{Signer, SigningKey};
use packpilot::{
    addons::{scan, Status},
    digest, verify, Envelope, Release,
};
use serde_json::{json, Value};

fn manifest() -> Value {
    let description = json!({"de":"Beispiel","en":"Example"});
    let entry = |folder: &str| json!({"folder":folder,"slug":"example","project":1,"file":2,"required":false});
    json!({
        "version":"demo 1","bytes":3,"sha256":digest(b"abc"),"published":1,"notes":[],
        "profile":{
            "name":"Test Suite","game":"Example","logo":"","directory":"Example","store_game":"demo",
            "path":["Sample","Plugins"],"processes":["Example*"],"suffixes":["_Demo",""],"interface_keys":["Interface-Demo","Interface"],
            "spec":{"modules":["Demo"],"marker":"X-Demo","interface":"42","libraries":[],"scripts":[]},
            "modules":[{"folder":"Demo","description":description}],
            "catalog":[
                {"folder":"Base","name":"Base","description":description},
                {"folder":"Extra","name":"Extra","description":description,"requires":["Base"]},
                {"folder":"Other","name":"Other","description":description,"alternative_to":"Base"}
            ]
        },
        "addons":[entry("Base"),entry("Extra"),entry("Other")]
    })
}
fn signed(data: &Value) -> Result<(Vec<u8>, String)> {
    let k = SigningKey::from_bytes(&[1; 32]);
    let payload = data.to_string();
    let e = Envelope {
        signature: STANDARD.encode(k.sign(payload.as_bytes()).to_bytes()),
        payload,
    };
    Ok((
        serde_json::to_vec(&e)?,
        STANDARD.encode(k.verifying_key().as_bytes()),
    ))
}
fn read(data: &Value) -> Result<Release> {
    let (bytes, key) = signed(data)?;
    verify(&bytes, &key)
}
#[test]
fn signed_profile_is_required_and_checked() -> Result<()> {
    let data = manifest();
    let (bytes, key) = signed(&data)?;
    let tampered = String::from_utf8(bytes)?.replace("Test Suite", "Changed");
    assert!(verify(tampered.as_bytes(), &key).is_err());
    let mut missing = data.clone();
    missing.as_object_mut().unwrap().remove("profile");
    assert!(read(&missing).is_err());
    for (field, value) in [
        ("/profile/marker", json!("invalid")),
        ("/profile/logo", json!("https://example.test/asset")),
        ("/profile/path/0", json!("..")),
        ("/profile/spec/modules/0", json!("../x")),
        ("/profile/catalog/1/requires/0", json!("unknown")),
        ("/addons/0/slug", json!("a/b")),
    ] {
        let mut bad = data.clone();
        if let Some(slot) = bad.pointer_mut(field) {
            *slot = value;
        } else {
            bad["profile"]["marker"] = value;
        }
        assert!(read(&bad).is_err(), "{field}");
    }
    let r = read(&data)?;
    assert_eq!(
        r.addons[0].web_url(&r.profile),
        "https://www.curseforge.com/demo/addons/example/files/2"
    );
    assert!(r.checked(&b"abc"[..]).is_ok());
    assert!(r.checked(&b"abd"[..]).is_err());
    Ok(())
}
#[test]
fn diagnostics_requires_a_signed_separate_wow_module() -> Result<()> {
    let mut data = manifest();
    assert!(read(&data)?.diagnostics.is_none());
    data["profile"]["store_game"] = json!("wow");
    data["profile"]["path"] = json!(["Interface", "AddOns"]);
    data["diagnostics"] = json!({
        "version": data["version"],
        "bytes": 4,
        "sha256": digest(b"demo"),
        "spec": {"modules":["!DemoErrors"],"marker":"X-Demo","interface":"42","libraries":[],"scripts":[]},
        "variable": "DemoErrors"
    });
    let verified = read(&data)?;
    assert_eq!(verified.diagnostics.unwrap().spec.modules, ["!DemoErrors"]);
    let (bytes, key) = signed(&data)?;
    let tampered = String::from_utf8(bytes)?.replace("DemoErrors", "OtherErrors");
    assert!(verify(tampered.as_bytes(), &key).is_err());
    for (field, value) in [
        ("/profile/path/0", json!("Other")),
        ("/profile/store_game", json!("demo")),
        ("/diagnostics/variable", json!("a/b")),
        ("/diagnostics/version", json!("other")),
        ("/diagnostics/sha256", data["sha256"].clone()),
        ("/diagnostics/spec/modules", json!(["Demo"])),
        ("/diagnostics/spec/modules", json!(["!First", "!Second"])),
        ("/diagnostics/spec/modules", json!(["!"])),
    ] {
        let mut bad = data.clone();
        *bad.pointer_mut(field).unwrap() = value;
        assert!(read(&bad).is_err(), "{field}");
    }
    data["profile"]["spec"]["modules"] = json!(["!demoerrors"]);
    data["profile"]["modules"][0]["folder"] = json!("!demoerrors");
    assert!(read(&data).is_err());
    Ok(())
}

#[test]
fn dependencies_and_alternatives_follow_the_profile() -> Result<()> {
    let mut r = read(&manifest())?;
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let check = |r: &Release| scan(Some(root), &r.profile, &r.addons);
    assert!(!check(&r)[0].required);
    let add = |name: &str| -> Result<()> {
        std::fs::create_dir(root.join(name))?;
        std::fs::write(
            root.join(name).join(format!("{name}_Demo.toc")),
            "## Interface-Demo: 42\n## Version: 1",
        )?;
        Ok(())
    };
    add("Other")?;
    assert!(check(&r)[0].alternative);
    add("Extra")?;
    let items = check(&r);
    assert!(items[0].required && !items[0].alternative);
    assert_eq!(items[1].status, Status::Installed);
    r.profile.catalog[1].requires.clear();
    assert!(!check(&r)[0].required);
    Ok(())
}

#[test]
fn documented_project_roundtrip() -> Result<()> {
    use std::{fs, path::Path};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/example");
    let mut project: Value = serde_json::from_slice(&fs::read(root.join("project.json"))?)?;
    let profile: packpilot::addons::Profile = serde_json::from_value(project["profile"].clone())?;
    let tmp = tempfile::tempdir()?;
    let zip = tmp.path().join("package.zip");
    let version = sb_addon_core::pack(&profile.spec, &root.join("AddOns"), &zip)?;
    let bytes = fs::read(&zip)?;
    project["version"] = json!(version);
    project["published"] = json!(1700000300);
    project["committed"] = json!(1700000000);
    project["bytes"] = json!(bytes.len());
    project["sha256"] = json!(digest(&bytes));
    let release = read(&project)?;
    assert_eq!(release.committed, Some(1700000000));
    release.checked(bytes.as_slice())?;
    let target = tmp.path().join("AddOns");
    fs::create_dir(&target)?;
    sb_addon_core::install(&release.profile.spec, &target, &zip, &release.version)?;
    assert_eq!(
        sb_addon_core::inspect(&release.profile.spec, &target)?,
        Some(version)
    );
    project["committed"] = json!(0);
    assert!(read(&project).is_err());
    Ok(())
}
