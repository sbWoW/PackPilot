pub mod addons;
pub mod app_release;
pub mod reports;
use anyhow::{bail, ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use ed25519_dalek::{Signature, VerifyingKey};
use reqwest::{
    blocking::{Client, Response},
    redirect, Url,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const MAX_PACKAGE: u64 = 64 * 1024 * 1024;
const MAX_MANIFEST: u64 = 128 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Release {
    pub version: String,
    pub published: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub committed: Option<u64>,
    pub bytes: u64,
    pub sha256: String,
    pub notes: Vec<String>,
    pub profile: addons::Profile,
    pub addons: Vec<addons::Addon>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diagnostics: Option<Diagnostics>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Diagnostics {
    pub version: String,
    pub bytes: u64,
    pub sha256: String,
    pub spec: sb_addon_core::Spec,
    pub variable: String,
}
#[derive(Serialize, Deserialize)]
pub struct Envelope {
    pub payload: String,
    pub signature: String,
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn valid_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}
pub fn key_bytes(text: &str) -> Result<[u8; 32]> {
    STANDARD
        .decode(text.trim())?
        .try_into()
        .map_err(|_| anyhow::anyhow!("Invalid key length"))
}
fn limited(input: impl Read, limit: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    input.take(limit + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= limit, "File exceeds size limit");
    Ok(bytes)
}
pub fn read_manifest(file: &Path) -> Result<Vec<u8>> {
    limited(File::open(file)?, MAX_MANIFEST)
}
pub fn verify(data: &[u8], public: &str) -> Result<Release> {
    ensure!(data.len() as u64 <= MAX_MANIFEST, "Manifest too large");
    let e: Envelope = serde_json::from_slice(data).context("Invalid manifest")?;
    let key = VerifyingKey::from_bytes(&key_bytes(public)?)?;
    key.verify_strict(
        e.payload.as_bytes(),
        &Signature::from_slice(&STANDARD.decode(e.signature)?)?,
    )
    .context("Invalid release signature")?;
    let r: Release = serde_json::from_str(&e.payload)?;
    ensure!(
        (1..=MAX_PACKAGE).contains(&r.bytes)
            && valid_digest(&r.sha256)
            && (1..=128).contains(&r.version.len())
            && !r.version.contains(char::is_control)
            && r.published > 0
            && r.committed
                .is_none_or(|t| (1..=8_640_000_000_000).contains(&t)),
        "Invalid release metadata"
    );
    r.profile.validate(&r.addons)?;
    if let Some(diagnostics) = &r.diagnostics {
        diagnostics.validate(&r)?;
    }
    Ok(r)
}
impl Release {
    pub fn file(&self) -> String {
        format!("{}.zip", self.sha256)
    }
    pub fn checked(&self, input: impl Read) -> Result<Vec<u8>> {
        check_package(input, self.bytes, &self.sha256)
    }
}
fn check_package(input: impl Read, expected: u64, hash: &str) -> Result<Vec<u8>> {
    ensure!(expected <= MAX_PACKAGE, "Package too large");
    let bytes = limited(input, expected)?;
    ensure!(
        bytes.len() as u64 == expected && digest(&bytes) == hash,
        "Package checksum mismatch"
    );
    Ok(bytes)
}
impl Diagnostics {
    fn validate(&self, release: &Release) -> Result<()> {
        self.spec.validate_diagnostics()?;
        let module = &self.spec.modules[0];
        ensure!(
            (1..=MAX_PACKAGE).contains(&self.bytes)
                && valid_digest(&self.sha256)
                && self.sha256 != release.sha256
                && self.version == release.version
                && (1..=128).contains(&self.version.len())
                && self.version.trim() == self.version
                && !self.version.contains('@')
                && !self.version.contains(char::is_control)
                && reports::valid_variable(&self.variable)
                && release.profile.store_game == "wow"
                && matches!(release.profile.path.as_slice(), [.., interface, addons]
                    if interface.eq_ignore_ascii_case("Interface")
                    && addons.eq_ignore_ascii_case("AddOns"))
                && !release
                    .profile
                    .spec
                    .modules
                    .iter()
                    .chain(release.addons.iter().map(|a| &a.folder))
                    .any(|name| name.eq_ignore_ascii_case(module)),
            "Invalid diagnostics package metadata"
        );
        Ok(())
    }
}
pub fn endpoint(value: &str) -> Result<String> {
    let url = Url::parse(value.trim()).context("Invalid server URL")?;
    ensure!(
        (url.scheme() == "https"
            || (url.scheme() == "http"
                && matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))))
            && url.host().is_some()
            && url.username().is_empty()
            && url.password().is_none()
            && url.path() == "/"
            && url.query().is_none()
            && url.fragment().is_none(),
        "Expected an HTTPS server URL"
    );
    Ok(url.origin().ascii_serialization())
}
pub fn http() -> Result<Client> {
    Ok(Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(75))
        .redirect(redirect::Policy::none())
        .build()?)
}
pub fn success(response: Response) -> Result<Response> {
    let status = response.status();
    if !status.is_success() {
        bail!("Server HTTP {}", status.as_u16())
    }
    Ok(response)
}
#[derive(Deserialize)]
struct Device {
    token: String,
}
pub fn activate(server: &str, code: &str) -> Result<String> {
    ensure!(
        code.len() == 32 && code.bytes().all(|c| c.is_ascii_hexdigit()),
        "Invalid invite"
    );
    let response = http()?
        .post(format!("{}/v1/activate", endpoint(server)?))
        .json(&serde_json::json!({"code":code}))
        .send()?;
    let device: Device = serde_json::from_slice(&limited(success(response)?, 4096)?)?;
    ensure!(
        device.token.len() == 64 && device.token.bytes().all(|c| c.is_ascii_hexdigit()),
        "Invalid activation response"
    );
    Ok(device.token)
}
pub fn latest(server: &str, token: &str, key: &str) -> Result<Release> {
    let response = http()?
        .get(format!("{}/v1/latest", endpoint(server)?))
        .bearer_auth(token)
        .send()?;
    verify(&limited(success(response)?, MAX_MANIFEST)?, key)
}
pub fn download(server: &str, token: &str, r: &Release) -> Result<Vec<u8>> {
    r.checked(package(server, token, &r.sha256)?)
}
pub fn download_diagnostics(server: &str, token: &str, r: &Diagnostics) -> Result<Vec<u8>> {
    check_package(package(server, token, &r.sha256)?, r.bytes, &r.sha256)
}
fn package(server: &str, token: &str, hash: &str) -> Result<Response> {
    let response = http()?
        .get(format!("{}/v1/packages/{hash}", endpoint(server)?))
        .bearer_auth(token)
        .send()?;
    success(response)
}
pub fn atomic_write(path: &Path, data: &[u8]) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().context("Missing parent")?)?;
    tmp.write_all(data)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoints() {
        assert_eq!(
            endpoint("https://updates.example/").unwrap(),
            "https://updates.example"
        );
        for bad in [
            "http://updates.example",
            "https://user@updates.example",
            "https://updates.example/?s=1",
            "file:///tmp",
        ] {
            assert!(endpoint(bad).is_err());
        }
    }
}
