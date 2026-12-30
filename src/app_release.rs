//! Signed application releases have a separate key and namespace from addon data.
use super::{digest, key_bytes, limited, success, Envelope, MAX_MANIFEST, MAX_PACKAGE};
use anyhow::{ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use ed25519_dalek::{Signature, VerifyingKey};
use semver::Version;
use serde::{Deserialize, Serialize};

pub const CHANNEL: &str = "https://github.com/sbWoW/PackPilot/releases";
// Only the public release client follows redirects. It has no device credentials.
fn github() -> Result<reqwest::blocking::Client> {
    use std::time::Duration;
    Ok(reqwest::blocking::Client::builder()
        .https_only(true)
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(90))
        .user_agent(concat!("PackPilot/", env!("CARGO_PKG_VERSION")))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() < 6
                && matches!(
                    attempt.url().host_str(),
                    Some(
                        "github.com"
                            | "release-assets.githubusercontent.com"
                            | "objects.githubusercontent.com"
                    )
                )
            {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()?)
}
const PUBLIC: &str = include_str!("../app-release.pub");
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
pub const TARGET: &str = if cfg!(all(windows, target_arch = "x86_64")) {
    "windows-x86_64"
} else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
    "darwin-aarch64"
} else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
    "linux-x86_64"
} else {
    "unsupported"
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AppRelease {
    pub target: String,
    pub version: String,
    pub published: u64,
    pub bytes: u64,
    pub sha256: String,
    pub notes: Vec<String>,
    pub signature: String,
}
pub struct Candidate {
    pub release: AppRelease,
    pub envelope: Vec<u8>,
}
impl AppRelease {
    pub fn checked(&self, bytes: &[u8]) -> Result<()> {
        ensure!(
            bytes.len() as u64 == self.bytes
                && self.bytes <= MAX_PACKAGE
                && digest(bytes) == self.sha256,
            "App update checksum mismatch"
        );
        Ok(())
    }
    pub fn newer_than(&self, current: &str) -> Result<bool> {
        Ok(Version::parse(&self.version)? > Version::parse(current)?)
    }
    pub fn url(&self) -> String {
        format!(
            "{CHANNEL}/download/v{}/{}-{}",
            self.version, self.target, self.sha256
        )
    }
    pub fn download(&self) -> Result<Vec<u8>> {
        ensure!(self.bytes <= MAX_PACKAGE, "App package too large");
        let body = success(github()?.get(self.url()).send()?)?;
        let data = limited(body, self.bytes)?;
        self.checked(&data)?;
        Ok(data)
    }
}

pub fn verify(data: &[u8], target: &str) -> Result<AppRelease> {
    verify_for(data, target, PUBLIC)
}
fn verify_for(data: &[u8], target: &str, public: &str) -> Result<AppRelease> {
    ensure!(data.len() as u64 <= MAX_MANIFEST, "App manifest too large");
    let e: Envelope = serde_json::from_slice(data)?;
    VerifyingKey::from_bytes(&key_bytes(public)?)?
        .verify_strict(
            e.payload.as_bytes(),
            &Signature::from_slice(&STANDARD.decode(e.signature)?)?,
        )
        .context("Invalid app signature")?;
    let r: AppRelease = serde_json::from_str(&e.payload)?;
    let v = Version::parse(&r.version)?;
    ensure!(
        r.target == target
            && matches!(target, "windows-x86_64" | "darwin-aarch64" | "linux-x86_64"),
        "Wrong app platform"
    );
    ensure!(
        v.pre.is_empty()
            && v.build.is_empty()
            && r.version.len() <= 64
            && (1..=MAX_PACKAGE).contains(&r.bytes)
            && r.published > 0
            && r.sha256.len() == 64
            && r.sha256
                .bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            && r.notes.len() <= 16
            && r.notes
                .iter()
                .all(|s| s.chars().count() <= 240 && !s.contains(char::is_control)),
        "Invalid app release metadata"
    );
    if target.starts_with("darwin-") {
        ensure!(
            !r.signature.is_empty()
                && r.signature.len() <= 4096
                && STANDARD.decode(&r.signature).is_ok(),
            "Missing Tauri signature"
        );
    } else {
        ensure!(r.signature.is_empty(), "Unexpected platform signature");
    }
    Ok(r)
}

pub fn latest(target: &str) -> Result<Option<Candidate>> {
    ensure!(
        matches!(target, "windows-x86_64" | "darwin-aarch64" | "linux-x86_64"),
        "Unsupported platform"
    );
    let res = github()?
        .get(format!("{CHANNEL}/latest/download/{target}.json"))
        .send()?;
    if res.status() == 404 {
        return Ok(None);
    }
    let envelope = limited(success(res)?, MAX_MANIFEST)?;
    let release = verify(&envelope, target)?;
    Ok(Some(Candidate { release, envelope }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
    #[test]
    fn separate_trust_platform_version_and_digest() -> Result<()> {
        let k = SigningKey::from_bytes(&[7; 32]);
        let public = STANDARD.encode(k.verifying_key().as_bytes());
        let target = "windows-x86_64";
        let r = AppRelease {
            target: target.into(),
            version: "0.10.0".into(),
            published: 1,
            bytes: 3,
            sha256: digest(b"app"),
            notes: vec![],
            signature: String::new(),
        };
        let payload = serde_json::to_string(&r)?;
        let mut env = Envelope {
            signature: STANDARD.encode(k.sign(payload.as_bytes()).to_bytes()),
            payload,
        };
        let raw = serde_json::to_vec(&env)?;
        assert_eq!(verify_for(&raw, target, &public)?, r);
        assert!(verify_for(&raw, "darwin-aarch64", &public).is_err());
        assert!(verify_for(&raw, "linux-x86_64", &public).is_err());
        let mut linux = r.clone();
        linux.target = "linux-x86_64".into();
        let body = serde_json::to_string(&linux)?;
        let signed = serde_json::to_vec(&Envelope {
            signature: STANDARD.encode(k.sign(body.as_bytes()).to_bytes()),
            payload: body,
        })?;
        assert_eq!(verify_for(&signed, "linux-x86_64", &public)?, linux);
        assert!(verify_for(&signed, "windows-x86_64", &public).is_err());
        assert!(verify(&raw, target).is_err());
        assert_ne!(PUBLIC.trim(), include_str!("../release.pub").trim());
        env.payload.push(' ');
        assert!(verify_for(&serde_json::to_vec(&env)?, target, &public).is_err());
        assert!(r.newer_than("0.9.9")? && !r.newer_than("0.10.0")? && !r.newer_than("1.0.0")?);
        assert_eq!(
            r.url(),
            format!(
                "{CHANNEL}/download/v0.10.0/windows-x86_64-{}",
                digest(b"app")
            )
        );
        r.checked(b"app")?;
        assert!(r.checked(b"bad").is_err() && r.checked(b"appx").is_err());
        Ok(())
    }
}
