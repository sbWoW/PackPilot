//! Validate addon packages and install them with reversible transactions.

mod archive;
mod transaction;

use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    fs::{self, Metadata},
    io,
    path::Path,
};

pub use archive::pack;
pub use transaction::{
    backup_version, diagnostics_pending, install, install_diagnostics_guarded, install_guarded,
    pending, recover, restore, restore_guarded,
};

const FILE_LIMIT: u64 = 16 * 1024 * 1024;
const TOTAL_LIMIT: u64 = 64 * 1024 * 1024;
const COUNT_LIMIT: usize = 4096;
const PATH_LIMIT: usize = 240;

/// The caller supplies the specification from its verified release manifest.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    pub modules: Vec<String>,
    pub interface: String,
    /// The TOC metadata key, whose value must be `1` in every module.
    pub marker: String,
    /// Required TOC references, relative to the first module.
    pub libraries: Vec<String>,
    /// Required nonempty files, relative to the first module.
    pub scripts: Vec<String>,
}

impl Spec {
    pub fn validate(&self) -> Result<()> {
        let first = self.modules.first().context("No modules specified")?;
        ensure!(self.modules.len() <= COUNT_LIMIT, "Too many modules");
        let mut modules = HashSet::new();
        for module in &self.modules {
            ensure!(!module.contains('/'), "Invalid module: {module}");
            ensure!(
                ![transaction::STATE, transaction::DIAGNOSTICS_STATE]
                    .iter()
                    .any(|state| module.eq_ignore_ascii_case(state)),
                "Reserved module: {module}"
            );
            check_path(&format!("{module}/{module}.toc"))?;
            ensure!(
                modules.insert(module.to_ascii_lowercase()),
                "Duplicate module: {module}"
            );
        }
        ensure!(
            !self.interface.is_empty()
                && self.interface.len() <= 256
                && self.interface.trim() == self.interface
                && !self.interface.chars().any(char::is_control),
            "Invalid interface"
        );
        ensure!(
            !self.marker.is_empty()
                && self.marker.len() <= 128
                && self
                    .marker
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c))
                && !self.marker.eq_ignore_ascii_case("Interface")
                && !self.marker.eq_ignore_ascii_case("Version"),
            "Invalid marker key"
        );
        for files in [&self.libraries, &self.scripts] {
            ensure!(files.len() <= COUNT_LIMIT, "Too many required files");
            let mut paths = HashSet::new();
            for file in files {
                let path = format!("{first}/{file}");
                check_path(&path)?;
                archive::package_path(self, &path)?;
                ensure!(
                    paths.insert(file.to_ascii_lowercase()),
                    "Duplicate required path: {file}"
                );
            }
        }
        Ok(())
    }

    pub fn validate_diagnostics(&self) -> Result<()> {
        self.validate()?;
        ensure!(
            matches!(self.modules.as_slice(), [module] if module.strip_prefix('!').is_some_and(|name| !name.is_empty())),
            "Expected one diagnostics module beginning with !"
        );
        Ok(())
    }
}

fn metadata(path: &Path) -> Result<Option<Metadata>> {
    let meta = match path.symlink_metadata() {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| path.display().to_string()),
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Reject all reparse points, including directory junctions.
        ensure!(
            meta.file_attributes() & 0x400 == 0,
            "Reparse point: {}",
            path.display()
        );
    }
    ensure!(
        meta.is_dir() || meta.is_file(),
        "Link or special file: {}",
        path.display()
    );
    Ok(Some(meta))
}

fn directory(path: &Path) -> Result<()> {
    ensure!(
        metadata(path)?.is_some_and(|m| m.is_dir()),
        "Expected directory: {}",
        path.display()
    );
    Ok(())
}

fn text_file(path: &Path, limit: u64) -> Result<String> {
    ensure!(
        metadata(path)?.is_some_and(|m| m.is_file() && m.len() <= limit),
        "Missing or oversized file: {}",
        path.display()
    );
    fs::read_to_string(path).with_context(|| path.display().to_string())
}

// Restrict the release to portable file names on macOS and Windows. This also
// excludes drive prefixes, alternate data streams and disguised separators.
fn check_path(path: &str) -> Result<()> {
    ensure!(
        path.len() <= PATH_LIMIT && path.split('/').count() <= 16,
        "Path too long"
    );
    let first = path.split('/').next().unwrap();
    for (index, part) in path.split('/').enumerate() {
        let allowed_prefix = index == 0 || (index == 1 && part.strip_suffix(".toc") == Some(first));
        let name = if allowed_prefix {
            part.strip_prefix('!').unwrap_or(part)
        } else {
            part
        };
        ensure!(
            !name.is_empty()
                && !part.ends_with(['.', ' '])
                && name
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_. ".contains(&c)),
            "Invalid path: {path}"
        );
        let stem = part
            .split('.')
            .next()
            .unwrap()
            .trim_end()
            .to_ascii_uppercase();
        let device = matches!(stem.as_str(), "CON" | "NUL" | "AUX" | "PRN")
            || matches!(
                stem.as_bytes(),
                [b'C', b'O', b'M', b'0'..=b'9'] | [b'L', b'P', b'T', b'0'..=b'9']
            );
        ensure!(!device, "Reserved path: {path}");
    }
    Ok(())
}

fn valid_version(version: &str) -> bool {
    !version.is_empty()
        && version.len() <= 256
        && version.trim() == version
        && !version.contains('@')
        && !version.chars().any(char::is_control)
}

#[derive(Default)]
struct Inventory {
    files: BTreeMap<String, u64>,
    directories: Vec<String>,
    names: HashSet<String>,
    total: u64,
    version: Option<String>,
}

impl Inventory {
    fn record(&mut self, name: &str, size: u64) -> Result<()> {
        check_path(name)?;
        ensure!(self.names.len() < COUNT_LIMIT, "Too many entries");
        ensure!(
            self.names.insert(name.to_ascii_lowercase()),
            "Duplicate path: {name}"
        );
        ensure!(
            size <= FILE_LIMIT && self.total + size <= TOTAL_LIMIT,
            "Too much data: {name}"
        );
        self.total += size;
        Ok(())
    }

    fn walk(&mut self, root: &Path, path: &str) -> Result<()> {
        for entry in fs::read_dir(root.join(path))? {
            let entry = entry?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("Invalid filename"))?;
            let relative = format!("{path}/{name}");
            let meta = metadata(&entry.path())?.context("File disappeared")?;
            self.record(&relative, if meta.is_file() { meta.len() } else { 0 })?;
            if meta.is_dir() {
                self.walk(root, &relative)?;
                self.directories.push(relative);
            } else {
                self.files.insert(relative, meta.len());
            }
        }
        Ok(())
    }

    fn module(&mut self, spec: &Spec, root: &Path, name: &str) -> Result<()> {
        directory(&root.join(name))?;
        self.walk(root, name)?;
        let toc = format!("{name}/{name}.toc");
        ensure!(self.files.contains_key(&toc), "Missing {toc}");
        let body = text_file(&root.join(&toc), 128 * 1024)?;
        let body = body.trim_start_matches('\u{feff}');
        let field = |key: &str| -> Result<&str> {
            let mut values = body
                .lines()
                .filter_map(|line| line.strip_prefix(key))
                .map(str::trim);
            let value = values
                .next()
                .with_context(|| format!("Missing {key} in {toc}"))?;
            ensure!(values.next().is_none(), "Repeated {key} in {toc}");
            Ok(value)
        };
        let marker = format!("## {}:", spec.marker);
        ensure!(field(&marker)? == "1", "Invalid marker in {toc}");
        ensure!(
            field("## Interface:")? == spec.interface,
            "Expected interface {} in {toc}",
            spec.interface
        );
        let version = field("## Version:")?;
        ensure!(
            valid_version(version),
            "Missing or unstamped version in {toc}"
        );
        ensure!(
            self.version.get_or_insert_with(|| version.to_owned()) == version,
            "Mixed versions in {toc}"
        );
        let mut refs = HashSet::new();
        for line in body
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
        {
            let file = line.replace('\\', "/");
            check_path(&file)?;
            ensure!(
                self.files
                    .get(&format!("{name}/{file}"))
                    .is_some_and(|n| *n > 0),
                "Missing or empty {file} referenced by {toc}"
            );
            refs.insert(file);
        }
        if name == spec.modules[0] {
            for file in &spec.libraries {
                ensure!(refs.contains(file), "Library missing from {toc}: {file}");
            }
            for file in &spec.scripts {
                ensure!(
                    self.files
                        .get(&format!("{name}/{file}"))
                        .is_some_and(|n| *n > 0),
                    "Missing library script: {file}"
                );
            }
        }
        Ok(())
    }

    fn read(spec: &Spec, root: &Path) -> Result<Self> {
        directory(root)?;
        let mut inventory = Self::default();
        for name in &spec.modules {
            if metadata(&root.join(name))?.is_some() {
                inventory.module(spec, root, name)?;
            }
        }
        if inventory.version.is_some() {
            for name in &spec.modules {
                ensure!(
                    inventory.files.contains_key(&format!("{name}/{name}.toc")),
                    "Incomplete installation: missing {name}"
                );
            }
        }
        Ok(inventory)
    }
}

/// Read-only. A missing installation is distinct from a damaged or foreign one.
pub fn inspect(spec: &Spec, addons: &Path) -> Result<Option<String>> {
    spec.validate()?;
    transaction::check_pending(addons, transaction::STATE)?;
    Ok(Inventory::read(spec, addons)?.version)
}

pub fn inspect_diagnostics(spec: &Spec, addons: &Path) -> Result<Option<String>> {
    spec.validate_diagnostics()?;
    transaction::check_pending(addons, transaction::DIAGNOSTICS_STATE)?;
    Ok(Inventory::read(spec, addons)?.version)
}

#[cfg(test)]
mod tests;
