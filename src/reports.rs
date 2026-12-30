//! Read a single addon-owned SavedVariables file per account, without running Lua.

mod lua;

use crate::{digest, endpoint, http, limited, success, valid_digest, Diagnostics};
use anyhow::{bail, ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashSet},
    fs::{self, File, Metadata, OpenOptions},
    io::{self, Write},
    ops::Range,
    path::{Path, PathBuf},
};

const MAX_RECORDS: usize = 50;
const MAX_ACCOUNTS: usize = 128;
const MAX_FILE: u64 = 8 * 1024 * 1024;
const MAX_SCAN: u64 = 16 * 1024 * 1024;
const MAX_PAYLOAD: usize = 192 * 1024;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    id: String,
    kind: String,
    message: String,
    stack: String,
    addon: String,
    first: u64,
    last: u64,
    count: u64,
    context: ReportContext,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ReportContext {
    character: String,
    realm: String,
    class: String,
    level: u32,
    locale: String,
    build: String,
    resolution: String,
    scale: f64,
    version: String,
    addons: Vec<InstalledAddon>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct InstalledAddon {
    name: String,
    version: String,
}

pub(crate) fn valid_variable(s: &str) -> bool {
    (1..=128).contains(&s.len())
        && s.as_bytes()
            .first()
            .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

impl Report {
    fn from_lua(mut value: Value, key: &str) -> Result<Self> {
        if let Some(addons) = value.pointer_mut("/context/addons") {
            if addons.as_object().is_some_and(|values| values.is_empty()) {
                *addons = Value::Array(Vec::new());
            }
        }
        let report: Self = serde_json::from_value(value)?;
        ensure!(
            report.id == key
                && (1..=64).contains(&key.len())
                && key
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c))
                && matches!(
                    report.kind.as_str(),
                    "error" | "LUA_WARNING" | "ADDON_ACTION_BLOCKED" | "ADDON_ACTION_FORBIDDEN"
                )
                && !report.message.trim().is_empty()
                && report.message.len() <= 2048
                && report.stack.len() <= 8192
                && (1..=8_640_000_000_000).contains(&report.first)
                && (report.first..=8_640_000_000_000).contains(&report.last)
                && (1..=2_147_483_647).contains(&report.count)
                && report.context.level <= 10_000
                && (0.0..=100.0).contains(&report.context.scale)
                && report.context.addons.len() <= 256,
            "Invalid saved report"
        );
        let c = &report.context;
        ensure!(
            [
                &report.addon,
                &c.character,
                &c.realm,
                &c.class,
                &c.locale,
                &c.build,
                &c.resolution,
                &c.version
            ]
            .into_iter()
            .chain(
                c.addons
                    .iter()
                    .flat_map(|addon| [&addon.name, &addon.version])
            )
            .all(|text| text.len() <= 128),
            "Oversized report context"
        );
        Ok(report)
    }

    fn shareable(&self) -> Self {
        let mut report = self.clone();
        let c = &mut report.context;
        report.message = redact(&report.message, 2048);
        if report.message.trim().is_empty() {
            report.message = "[redacted]".into();
        }
        report.stack = redact(&report.stack, 8192);
        for text in [
            &mut report.addon,
            &mut c.character,
            &mut c.realm,
            &mut c.class,
            &mut c.locale,
            &mut c.build,
            &mut c.resolution,
            &mut c.version,
        ]
        .into_iter()
        .chain(
            c.addons
                .iter_mut()
                .flat_map(|addon| [&mut addon.name, &mut addon.version]),
        ) {
            *text = redact(text, 128);
        }
        report
    }
}

// Free-form Lua errors can contain arbitrary strings. Keep relative game
// addon paths useful, and remove lines with recognizable sensitive material.
fn redact(text: &str, max_bytes: usize) -> String {
    let mut result = text
        .split_inclusive('\n')
        .map(|line| {
            let lower = line.to_ascii_lowercase();
            let sensitive = [
                "authorization",
                "bearer ",
                "password",
                "passwd",
                "api_key",
                "api-key",
                "api key",
                "apikey",
                "access_token",
                "device_token",
                "token=",
                "token:",
                "secret=",
                "secret:",
                "invite code",
                "private key",
                "https:",
                "http:",
                "file:",
            ]
            .iter()
            .any(|value| lower.contains(value));
            let private_token = line.split_whitespace().any(|token| {
                let plain =
                    token.trim_matches(|c: char| !c.is_alphanumeric() && !"/\\_-+".contains(c));
                let looks_opaque = plain.len() >= 32
                    && plain
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"_+-=".contains(&c));
                let path = plain.replace('\\', "/").to_ascii_lowercase();
                let has_path = path.contains('/') || plain.starts_with('~');
                let addon_path = (path.starts_with("interface/addons/")
                    || path.starts_with("addons/"))
                    && !path.contains("/../")
                    && !path.contains("//")
                    && !path.ends_with("/..");
                let email_like = token.split_once('@').is_some_and(|(local, host)| {
                    !local.is_empty() && host.contains('.') && !host.starts_with('.')
                });
                looks_opaque || email_like || (has_path && !addon_path)
            });
            if sensitive || private_token {
                return if line.ends_with('\n') {
                    "[redacted]\n".into()
                } else {
                    "[redacted]".into()
                };
            }
            line.chars()
                .filter(|c| !c.is_control() || matches!(c, '\t' | '\n'))
                .collect::<String>()
        })
        .collect::<String>();
    let mut cut = result.len().min(max_bytes);
    while !result.is_char_boundary(cut) {
        cut -= 1;
    }
    result.truncate(cut);
    result
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Ack {
    pub scope: String,
    pub source: String,
    pub reference: String,
    pub fingerprint: String,
    pub receipt: String,
}

impl Ack {
    pub fn key(&self) -> (&str, &str) {
        (&self.reference, &self.fingerprint)
    }
}

#[derive(Clone, Serialize)]
pub struct Preview {
    pub reference: String,
    pub report: Report,
    #[serde(skip)]
    pub scope: String,
    #[serde(skip)]
    pub source: String,
    #[serde(skip)]
    pub fingerprint: String,
}

impl Preview {
    pub fn matches(&self, ack: &Ack) -> bool {
        self.scope == ack.scope
            && self.source == ack.source
            && self.reference == ack.reference
            && self.fingerprint == ack.fingerprint
    }
}

#[derive(Serialize)]
pub struct Summary {
    pub reference: String,
    message: String,
    character: String,
    realm: String,
    count: u64,
    last: u64,
}

impl Summary {
    fn new(reference: String, report: &Report) -> Self {
        let first = report
            .message
            .lines()
            .find(|line| !line.trim().is_empty())
            .unwrap_or_default();
        Self {
            reference,
            message: redact(first, 180),
            character: redact(&report.context.character, 128),
            realm: redact(&report.context.realm, 128),
            count: report.count,
            last: report.last,
        }
    }
}

struct Source {
    key: String,
    path: PathBuf,
    text: String,
    entries: Vec<lua::Entry>,
}

impl Source {
    fn rewrite(
        &self,
        ranges: impl Iterator<Item = Range<usize>>,
        guard: &impl Fn() -> Result<()>,
    ) -> Result<()> {
        guard()?;
        let parent = self
            .path
            .parent()
            .context("Missing saved variables directory")?;
        ensure!(
            parent.canonicalize()? == parent,
            "Saved variables directory changed"
        );
        let mut rewritten = tempfile::NamedTempFile::new_in(parent)?;
        let mut last = 0;
        for range in ranges {
            rewritten.write_all(&self.text.as_bytes()[last..range.start])?;
            last = range.end;
        }
        rewritten.write_all(&self.text.as_bytes()[last..])?;
        rewritten.as_file().sync_all()?;
        guard()?;
        ensure!(
            read_text(&self.path, MAX_FILE)? == self.text,
            "Saved reports changed"
        );
        rewritten.persist(&self.path).map_err(|error| error.error)?;
        Ok(())
    }
}

pub struct Collection {
    scope: String,
    sources: Vec<Source>,
    unreadable: HashSet<String>,
    truncated: bool,
    pub incomplete: bool,
}

impl Collection {
    pub fn read(api: &str, addons: &Path, info: &Diagnostics) -> Result<Self> {
        info.spec.validate_diagnostics()?;
        ensure!(valid_variable(&info.variable), "Invalid saved variable");
        let module = &info.spec.modules[0];
        let saved_name = format!("{module}.lua");
        let base = addons
            .parent()
            .and_then(Path::parent)
            .context("Missing game directory")?;
        let root = base.join("WTF").join("Account");
        let scope = digest(&serde_json::to_vec(&(api, addons, module, &info.variable))?);
        let mut collection = Self {
            scope,
            sources: Vec::new(),
            unreadable: HashSet::new(),
            truncated: false,
            incomplete: false,
        };
        if !regular_dir(&base.join("WTF"))? || !regular_dir(&root)? {
            return Ok(collection);
        }

        let mut budget = MAX_SCAN;
        for (index, account) in fs::read_dir(root)?.enumerate() {
            if index >= MAX_ACCOUNTS {
                collection.truncated = true;
                break;
            }
            let Ok(account) = account else {
                collection.truncated = true;
                continue;
            };
            let account = account.path();
            let dir = account.join("SavedVariables");
            let path = dir.join(&saved_name);
            let key = digest(path.as_os_str().as_encoded_bytes());
            let source = (|| -> Result<Option<Source>> {
                if !regular_dir(&account)? || !regular_dir(&dir)? {
                    return Ok(None);
                }
                let Some(meta) = path_metadata(&path)? else {
                    return Ok(None);
                };
                if !meta.is_file() || is_link(&meta) {
                    return Ok(None);
                }
                let expected = meta.len();
                ensure!(
                    expected <= MAX_FILE && expected <= budget,
                    "Oversized saved reports"
                );
                budget -= expected;
                let text = read_text(&path, expected)?;
                let entries = lua::parse(&text, &info.variable)?;
                Ok(Some(Source {
                    key: key.clone(),
                    path,
                    text,
                    entries,
                }))
            })();
            match source {
                Ok(Some(source)) => {
                    collection.incomplete |=
                        source.entries.iter().any(|entry| entry.report.is_none());
                    collection.sources.push(source);
                }
                Ok(None) => (),
                Err(_) => {
                    collection.unreadable.insert(key);
                }
            }
        }
        collection.incomplete |= collection.truncated || !collection.unreadable.is_empty();
        Ok(collection)
    }

    pub fn scope(&self) -> &str {
        &self.scope
    }

    fn reference(source: &Source, entry: &lua::Entry) -> String {
        let mut key = source.path.as_os_str().as_encoded_bytes().to_vec();
        key.push(0);
        key.extend(entry.key.as_bytes());
        digest(&key)
    }

    fn fingerprint(report: &Report) -> String {
        digest(&serde_json::to_vec(report).expect("A validated report is serializable"))
    }

    fn confirmed(&self, acks: &[Ack], key: &str, report: &Report) -> bool {
        acks.iter().any(|ack| {
            ack.scope == self.scope
                && ack.reference == key
                && ack.fingerprint == Self::fingerprint(report)
        })
    }

    pub fn find(&self, reference: &str) -> Option<Preview> {
        let (source, report) = self.sources.iter().find_map(|source| {
            source.entries.iter().find_map(|entry| {
                entry
                    .report
                    .as_ref()
                    .filter(|_| Self::reference(source, entry) == reference)
                    .map(|report| (source, report))
            })
        })?;
        Some(Preview {
            reference: reference.to_owned(),
            report: report.shareable(),
            scope: self.scope.clone(),
            source: source.key.clone(),
            fingerprint: Self::fingerprint(report),
        })
    }

    pub fn summaries(&self, acks: &[Ack]) -> Vec<Summary> {
        let mut result = self
            .sources
            .iter()
            .flat_map(|source| {
                source.entries.iter().filter_map(|entry| {
                    let report = entry.report.as_ref()?;
                    let key = Self::reference(source, entry);
                    (!self.confirmed(acks, &key, report)).then_some((key, report))
                })
            })
            .collect::<Vec<_>>();
        result.sort_unstable_by(|(a, first), (b, second)| {
            second.last.cmp(&first.last).then_with(|| a.cmp(b))
        });
        result
            .into_iter()
            .take(MAX_RECORDS)
            .map(|(key, report)| Summary::new(key, report))
            .collect()
    }

    /// Return the references whose exact acknowledged contents were removed,
    /// had changed, or were known absent. Other acknowledgments stay pending.
    pub fn clear<'a>(
        &self,
        acks: &'a [Ack],
        guard: impl Fn() -> Result<()>,
    ) -> HashSet<(&'a str, &'a str)> {
        let mut settled = HashSet::new();
        let mut by_source = BTreeMap::<&str, Vec<&Ack>>::new();
        for ack in acks.iter().filter(|ack| self.scope == ack.scope) {
            by_source.entry(&ack.source).or_default().push(ack);
        }
        for (key, acks) in by_source {
            let Some(source) = self.sources.iter().find(|source| source.key == key) else {
                if !self.truncated && !self.unreadable.contains(key) {
                    settled.extend(acks.into_iter().map(Ack::key));
                }
                continue;
            };
            let entries = source
                .entries
                .iter()
                .map(|entry| (Self::reference(source, entry), entry))
                .collect::<BTreeMap<_, _>>();
            let mut remove = BTreeMap::new();
            for ack in acks {
                if let Some(entry) = entries.get(&ack.reference) {
                    let Some(report) = &entry.report else {
                        continue;
                    };
                    if ack.fingerprint == Self::fingerprint(report) {
                        remove.insert(entry.range.start, (entry.range.clone(), ack.key()));
                        continue;
                    }
                }
                settled.insert(ack.key());
            }
            if !remove.is_empty()
                && source
                    .rewrite(remove.values().map(|(range, _)| range.clone()), &guard)
                    .is_ok()
            {
                settled.extend(remove.into_values().map(|(_, key)| key));
            }
        }
        settled
    }
}

fn path_metadata(path: &Path) -> Result<Option<Metadata>> {
    match path.symlink_metadata() {
        Ok(meta) => Ok(Some(meta)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn is_link(meta: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Includes directory junctions, which are also reparse points.
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

fn regular_dir(path: &Path) -> Result<bool> {
    Ok(path_metadata(path)?.is_some_and(|meta| meta.is_dir() && !is_link(&meta)))
}

fn open_regular(path: &Path) -> Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_FLAG_OPEN_REPARSE_POINT prevents following final-component links.
        options.custom_flags(0x00200000);
    }
    ensure!(path.canonicalize()? == path, "Saved file changed");
    let file = options.open(path)?;
    let meta = file.metadata()?;
    ensure!(
        meta.is_file() && !is_link(&meta),
        "Expected a regular saved file"
    );
    Ok(file)
}

fn read_text(path: &Path, limit: u64) -> Result<String> {
    let file = open_regular(path)?;
    ensure!(file.metadata()?.len() <= limit, "Oversized saved reports");
    Ok(String::from_utf8(limited(file, limit)?)?)
}

#[derive(Deserialize)]
struct Receipt {
    id: String,
}

pub fn send(server: &str, token: &str, preview: &Preview) -> Result<String> {
    let json = serde_json::to_vec(&preview.report)?;
    ensure!(json.len() <= MAX_PAYLOAD, "Oversized report");
    let response = http()?
        .post(format!("{}/v1/reports", endpoint(server)?))
        .bearer_auth(token)
        .json(&serde_json::json!({ "data": STANDARD.encode(json) }))
        .send()?;
    if !matches!(response.status().as_u16(), 200 | 201) {
        success(response)?;
        bail!("Unexpected report response");
    }
    let receipt: Receipt = serde_json::from_slice(&limited(response, 4096)?)?;
    ensure!(valid_digest(&receipt.id), "Invalid report receipt");
    Ok(receipt.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sb_addon_core::Spec;

    const ENTRY: &str = include_str!("../tests/fixtures/report.lua");
    const VARIABLE: &str = "DemoErrors";

    fn metadata() -> Diagnostics {
        Diagnostics {
            version: "1.0".into(),
            bytes: 42,
            sha256: "a".repeat(64),
            variable: VARIABLE.into(),
            spec: Spec {
                modules: vec!["!DemoErrors".into()],
                interface: "100000".into(),
                marker: "Demo".into(),
                libraries: vec![],
                scripts: vec![],
            },
        }
    }

    fn body(entry: &str) -> String {
        format!("{VARIABLE} = {{\n{entry}}}\n")
    }

    struct Fixture {
        _dir: tempfile::TempDir,
        addons: PathBuf,
        accounts: PathBuf,
        info: Diagnostics,
    }

    impl Fixture {
        fn new() -> Result<Self> {
            let dir = tempfile::tempdir()?;
            let base = dir.path().canonicalize()?;
            let addons = base.join("Interface").join("AddOns");
            let accounts = base.join("WTF").join("Account");
            fs::create_dir_all(&addons)?;
            fs::create_dir_all(&accounts)?;
            Ok(Self {
                _dir: dir,
                addons,
                accounts,
                info: metadata(),
            })
        }

        fn saved(&self, account: &str, data: &str) -> Result<PathBuf> {
            let parent = self.accounts.join(account).join("SavedVariables");
            fs::create_dir_all(&parent)?;
            let path = parent.join("!DemoErrors.lua");
            fs::write(&path, data)?;
            Ok(path)
        }

        fn read(&self, api: &str) -> Result<Collection> {
            Collection::read(api, &self.addons, &self.info)
        }
    }

    fn receipt(preview: Preview) -> Ack {
        Ack {
            scope: preview.scope,
            source: preview.source,
            reference: preview.reference,
            fingerprint: preview.fingerprint,
            receipt: "a".repeat(64),
        }
    }

    #[test]
    fn reads_literal_tables_and_redacts_preview() -> Result<()> {
        let fixture = Fixture::new()?;
        let source = ENTRY
            .replace(
                "Example error",
                r#"Example error C:\\Users\\Demo\\hidden.lua"#,
            )
            .replace("0.75", "7.5e-1")
            .replace("[\"character\"] = \"Example\"", "character = \"Dém\\111\"")
            .replace("                {\n", "                [1] = {\n");
        fixture.saved("Demo", &body(&source))?;
        let records = fixture.read("https://updates.example")?;
        assert!(!records.incomplete);
        let rows = records.summaries(&[]);
        assert_eq!(rows.len(), 1);
        let preview = records.find(&rows[0].reference).unwrap();
        assert_eq!(preview.report.message, "[redacted]");
        assert_eq!(preview.report.context.character, "Démo");
        assert_eq!(preview.report.context.scale, 0.75);
        assert!(preview
            .report
            .stack
            .starts_with("Interface/AddOns/Demo/Example.lua:5"));
        assert!(!serde_json::to_string(&preview)?.contains("hidden.lua"));
        Ok(())
    }

    #[test]
    fn cleanup_preserves_other_accounts_records_and_concurrent_changes() -> Result<()> {
        const API: &str = "https://updates.example";
        let fixture = Fixture::new()?;
        let second = ENTRY.replace("demo-1", "demo-2");
        let primary = fixture.saved("First", &body(&format!("{ENTRY}{second}")))?;
        let other = fixture.saved("Other", &body(ENTRY))?;
        let records = fixture.read(API)?;
        assert_eq!(records.summaries(&[]).len(), 3);
        let entry = &records
            .sources
            .iter()
            .find(|source| source.path == primary)
            .unwrap()
            .entries[0];
        let reference = Collection::reference(
            records
                .sources
                .iter()
                .find(|source| source.path == primary)
                .unwrap(),
            entry,
        );
        let ack = receipt(records.find(&reference).unwrap());
        assert_eq!(records.summaries(std::slice::from_ref(&ack)).len(), 2);

        let other_provider = fixture.read("https://example.test")?;
        assert!(other_provider
            .clear(std::slice::from_ref(&ack), || Ok(()))
            .is_empty());
        assert_eq!(fixture.read(API)?.summaries(&[]).len(), 3);
        assert!(records
            .clear(std::slice::from_ref(&ack), || anyhow::bail!(
                "Game is running"
            ))
            .is_empty());
        assert_eq!(fixture.read(API)?.summaries(&[]).len(), 3);

        let changed = ENTRY.replace("[\"count\"] = 2", "[\"count\"] = 3");
        fs::write(&primary, body(&format!("{changed}{second}")))?;
        assert!(records
            .clear(std::slice::from_ref(&ack), || Ok(()))
            .is_empty());
        let newer = fixture.read(API)?;
        assert_eq!(newer.summaries(std::slice::from_ref(&ack)).len(), 3);
        assert!(newer
            .clear(std::slice::from_ref(&ack), || Ok(()))
            .contains(&ack.key()));
        assert_eq!(
            fs::read_to_string(&primary)?,
            body(&format!("{changed}{second}"))
        );

        let confirmed = receipt(newer.find(&reference).unwrap());
        assert_eq!(newer.clear(&[confirmed], || Ok(())).len(), 1);
        // Whitespace around the removed entry stays exactly as it was.
        assert_eq!(
            fs::read_to_string(&primary)?,
            body(&format!("    \n{second}"))
        );
        assert_eq!(fs::read_to_string(&other)?, body(ENTRY));
        Ok(())
    }

    #[test]
    fn cleanup_settles_readable_accounts_independently() -> Result<()> {
        let fixture = Fixture::new()?;
        let primary = fixture.saved("First", &body(ENTRY))?;
        let broken = fixture.saved("Other", &body(ENTRY))?;
        let missing = fixture.saved("Third", &body(ENTRY))?;
        let changed = fixture.saved("Fourth", &body(ENTRY))?;
        let api = "https://updates.example";
        let scan = fixture.read(api)?;
        let mut acks = Vec::new();
        for path in [&primary, &broken, &missing, &changed] {
            let source = scan
                .sources
                .iter()
                .find(|source| source.path == *path)
                .unwrap();
            acks.push(receipt(
                scan.find(&Collection::reference(source, &source.entries[0]))
                    .unwrap(),
            ));
        }
        fs::write(&broken, "truncated saved data")?;
        fs::write(&missing, body(""))?;
        let updated = body(&ENTRY.replace("Example error", "Changed content"));
        fs::write(&changed, &updated)?;

        let scan = fixture.read(api)?;
        assert!(scan.incomplete);
        let settled = scan.clear(&acks, || Ok(()));
        assert_eq!(settled.len(), 3);
        assert!(!settled.contains(&acks[1].key()));
        assert!(scan
            .summaries(&acks)
            .iter()
            .any(|row| row.reference == acks[3].reference));
        assert_eq!(
            fs::read_to_string(primary)?.trim(),
            format!("{VARIABLE} = {{\n    \n}}")
        );
        assert_eq!(fs::read_to_string(broken)?, "truncated saved data");
        assert_eq!(fs::read_to_string(changed)?, updated);
        Ok(())
    }

    #[test]
    fn cleanup_rechecks_file_after_final_game_guard() -> Result<()> {
        let fixture = Fixture::new()?;
        let saved = fixture.saved("Demo", &body(ENTRY))?;
        let scan = fixture.read("https://updates.example")?;
        let ack = receipt(scan.find(&scan.summaries(&[])[0].reference).unwrap());
        let count = std::cell::Cell::new(0);
        let newer = body(&ENTRY.replace("Example error", "Changed content"));
        let settled = scan.clear(std::slice::from_ref(&ack), || {
            count.set(count.get() + 1);
            if count.get() == 2 {
                fs::write(&saved, &newer)?;
            }
            Ok(())
        });
        assert_eq!(count.get(), 2);
        assert!(settled.is_empty());
        assert_eq!(fs::read_to_string(saved)?, newer);
        Ok(())
    }

    #[test]
    fn cleanup_preserves_new_receipt_when_removal_fails() -> Result<()> {
        let fixture = Fixture::new()?;
        let saved = fixture.saved("Demo", &body(ENTRY))?;
        let api = "https://updates.example";
        let old = fixture.read(api)?;
        let row = &old.summaries(&[])[0];
        let old_ack = receipt(old.find(&row.reference).unwrap());
        let newer = body(&ENTRY.replace("[\"count\"] = 2", "[\"count\"] = 3"));
        fs::write(&saved, &newer)?;
        let current = fixture.read(api)?;
        let new_ack = receipt(current.find(&old_ack.reference).unwrap());
        assert_ne!(old_ack.fingerprint, new_ack.fingerprint);
        let acks = [old_ack, new_ack];
        let settled = current.clear(&acks, || bail!("Game is running"));
        assert_eq!(settled, HashSet::from([acks[0].key()]));
        assert_eq!(fs::read_to_string(&saved)?, newer);
        assert!(current.summaries(&acks[1..]).is_empty());
        let settled = current.clear(&acks[1..], || Ok(()));
        assert_eq!(settled, HashSet::from([acks[1].key()]));
        assert!(fixture.read(api)?.summaries(&[]).is_empty());
        Ok(())
    }

    #[test]
    fn rejects_executable_or_ambiguous_documents() {
        for source in [
            format!("{VARIABLE} = setmetatable({{}}, {{}})"),
            format!("{} return", body(ENTRY)),
            body(&format!("{ENTRY}{ENTRY}")),
            body(r#"["demo-1"] = function() end,"#),
            body(r#"["demo-1"] = {{{{{{{}}}}}}},"#),
        ] {
            assert!(lua::parse(&source, VARIABLE).is_err());
        }
        let malformed = ENTRY.replace("[\"kind\"] = \"error\"", "[\"kind\"] = \"unknown\"");
        let entries = lua::parse(&body(&malformed), VARIABLE).unwrap();
        assert!(entries[0].report.is_none());
    }

    #[cfg(unix)]
    #[test]
    fn skips_symlinks_and_oversized_saved_files() -> Result<()> {
        use std::os::unix::fs::symlink;
        let fixture = Fixture::new()?;
        let outside = fixture.saved("Real", &body(ENTRY))?;
        symlink(
            outside.parent().unwrap().parent().unwrap(),
            fixture.accounts.join("Linked"),
        )?;
        let linked = fixture.accounts.join("Other").join("SavedVariables");
        fs::create_dir_all(&linked)?;
        symlink(outside, linked.join("!DemoErrors.lua"))?;
        let oversized = fixture.saved("Large", "")?;
        File::options()
            .write(true)
            .open(oversized)?
            .set_len(MAX_FILE + 1)?;
        let scan = fixture.read("https://updates.example")?;
        assert!(scan.incomplete);
        assert_eq!(scan.summaries(&[]).len(), 1);
        Ok(())
    }
}
