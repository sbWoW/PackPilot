//! Inspect only regular TOC headers. Signed data supplies all names and relationships.
use anyhow::{ensure, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use sb_addon_core::Spec;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::File,
    io::{self, Read},
    path::Path,
};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Addon {
    pub folder: String,
    pub slug: String,
    pub project: u32,
    pub file: u32,
    pub required: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Text {
    pub de: String,
    pub en: String,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Module {
    pub folder: String,
    pub description: Text,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Details {
    pub folder: String,
    pub name: String,
    pub description: Text,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default)]
    pub alternative_to: Option<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    pub game: String,
    pub logo: String,
    pub store_game: String,
    pub directory: String,
    pub path: Vec<String>,
    pub processes: Vec<String>,
    pub suffixes: Vec<String>,
    pub interface_keys: Vec<String>,
    pub spec: Spec,
    pub modules: Vec<Module>,
    pub catalog: Vec<Details>,
}
fn label(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 256 && !s.chars().any(char::is_control)
}
fn segment(s: &str) -> bool {
    label(s)
        && s.len() <= 80
        && s.trim() == s
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b" _!-".contains(&c))
}
impl Profile {
    pub fn validate(&self, items: &[Addon]) -> Result<()> {
        self.spec.validate()?;
        ensure!(
            !self.store_game.is_empty()
                && self
                    .store_game
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                && label(&self.name)
                && label(&self.game)
                && segment(&self.directory)
                && (2..=6).contains(&self.path.len())
                && self.path.iter().all(|p| segment(p))
                && (1..=32).contains(&self.processes.len())
                && self.processes.iter().all(|p| {
                    let prefix = p.strip_suffix('*').unwrap_or(p);
                    segment(prefix) && prefix.len() >= 3
                })
                && (1..=10).contains(&self.suffixes.len())
                && self.suffixes.iter().all(|p| p.is_empty() || segment(p))
                && (1..=10).contains(&self.interface_keys.len())
                && self.interface_keys.iter().all(|p| segment(p)),
            "Invalid game configuration"
        );
        if !self.logo.is_empty() {
            let png = STANDARD.decode(
                self.logo
                    .strip_prefix("data:image/png;base64,")
                    .unwrap_or(""),
            )?;
            ensure!(
                png.len() >= 24
                    && png.starts_with(b"\x89PNG\r\n\x1a\n")
                    && &png[12..16] == b"IHDR"
                    && [16, 20].iter().all(|&i| (1..=512)
                        .contains(&u32::from_be_bytes(png[i..i + 4].try_into().unwrap()))),
                "Invalid profile image"
            );
        }
        let translated = |t: &Text| label(&t.de) && label(&t.en);
        ensure!(
            self.modules
                .iter()
                .map(|m| &m.folder)
                .eq(&self.spec.modules)
                && self.modules.iter().all(|m| translated(&m.description)),
            "Invalid module descriptions"
        );
        ensure!(
            items.len() <= 64 && self.catalog.len() == items.len(),
            "Invalid catalog size"
        );
        let mut names = HashSet::new();
        for a in items {
            ensure!(
                segment(&a.folder)
                    && names.insert(a.folder.to_ascii_lowercase())
                    && !self
                        .spec
                        .modules
                        .iter()
                        .any(|m| m.eq_ignore_ascii_case(&a.folder))
                    && (1..=100).contains(&a.slug.len())
                    && a.slug
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                    && a.project > 0
                    && a.file > 0,
                "Invalid catalog entry"
            );
        }
        let mut seen = HashSet::new();
        for d in &self.catalog {
            let related = |s: &String| s != &d.folder && items.iter().any(|a| &a.folder == s);
            ensure!(
                items.iter().any(|a| a.folder == d.folder)
                    && seen.insert(&d.folder)
                    && label(&d.name)
                    && translated(&d.description)
                    && d.requires.iter().all(related)
                    && d.alternative_to.as_ref().is_none_or(related),
                "Invalid catalog relationship"
            );
        }
        Ok(())
    }
}
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Installed,
    Missing,
    Incompatible,
    Unreadable,
}
#[derive(Serialize, Debug)]
pub struct Check {
    pub folder: String,
    pub name: String,
    pub description: Text,
    pub required: bool,
    pub status: Status,
    pub alternative: bool,
    pub version: Option<String>,
}

pub fn scan(root: Option<&Path>, profile: &Profile, items: &[Addon]) -> Vec<Check> {
    let mut checks: Vec<_> = items
        .iter()
        .map(|a| {
            let d = profile
                .catalog
                .iter()
                .find(|d| d.folder == a.folder)
                .expect("validated catalog");
            let (status, version) = root.map_or((Status::Missing, None), |p| {
                a.inspect(p, profile).unwrap_or((Status::Unreadable, None))
            });
            Check {
                folder: a.folder.clone(),
                name: d.name.clone(),
                description: d.description.clone(),
                required: a.required,
                status,
                alternative: false,
                version,
            }
        })
        .collect();
    // Resolve requirements to a fixed point, including transitive dependencies.
    loop {
        let mut changed = false;
        for d in &profile.catalog {
            if checks
                .iter()
                .any(|c| c.folder == d.folder && (c.required || c.status == Status::Installed))
            {
                for c in &mut checks {
                    if !c.required && d.requires.contains(&c.folder) {
                        c.required = true;
                        changed = true
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    for d in &profile.catalog {
        if let Some(base) = &d.alternative_to {
            let other = checks.iter().find(|c| c.folder == d.folder).unwrap();
            let covered = other.required || other.status == Status::Installed;
            for c in &mut checks {
                if !c.required
                    && (c.folder == d.folder
                        || (&c.folder == base && covered && c.status != Status::Installed))
                {
                    c.alternative = true;
                }
            }
        }
    }
    checks
}
fn fields(toc: &str) -> impl Iterator<Item = (&str, &str)> {
    toc.trim_start_matches('\u{feff}')
        .lines()
        .filter_map(|line| {
            let (key, value) = line.trim().strip_prefix("##")?.split_once(':')?;
            Some((key.trim(), value.trim()))
        })
}
fn words(value: &str) -> impl Iterator<Item = &str> {
    value
        .split(|c: char| c == ',' || c.is_ascii_whitespace())
        .filter(|s| !s.is_empty())
}
fn regular(path: &Path, dir: bool) -> io::Result<bool> {
    let metadata = match path.symlink_metadata() {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Err(io::Error::other("reparse point"));
        }
    }
    if (dir && metadata.is_dir()) || (!dir && metadata.is_file()) {
        Ok(true)
    } else {
        Err(io::Error::other("unexpected addon entry"))
    }
}
impl Addon {
    pub fn app_url(&self) -> String {
        format!(
            "curseforge://install?addonId={}&fileId={}",
            self.project, self.file
        )
    }
    pub fn web_url(&self, profile: &Profile) -> String {
        format!(
            "https://www.curseforge.com/{}/addons/{}/files/{}",
            profile.store_game, self.slug, self.file
        )
    }
    fn inspect(&self, root: &Path, profile: &Profile) -> io::Result<(Status, Option<String>)> {
        let dir = root.join(&self.folder);
        if !regular(&dir, true)? {
            return Ok((Status::Missing, None));
        }
        for suffix in &profile.suffixes {
            let path = dir.join(format!("{}{suffix}.toc", self.folder));
            if !regular(&path, false)? {
                continue;
            }

            let mut bytes = Vec::new();
            File::open(path)?.take(65536).read_to_end(&mut bytes)?;
            let header = String::from_utf8_lossy(&bytes);
            let get = |key: &str| {
                fields(&header)
                    .find(|(k, _)| k.eq_ignore_ascii_case(key))
                    .map(|(_, v)| v)
            };
            let version = get("Version")
                .filter(|v| !v.is_empty())
                .map(|v| v.chars().take(80).collect());
            let status = match profile.interface_keys.iter().find_map(|k| get(k)) {
                Some(v) if words(v).any(|n| n == profile.spec.interface) => Status::Installed,
                Some(_) => Status::Incompatible,
                None => Status::Unreadable,
            };
            return Ok((status, version));
        }
        Ok((Status::Missing, None))
    }
}
