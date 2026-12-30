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
