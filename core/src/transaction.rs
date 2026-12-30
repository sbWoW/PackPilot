use super::*;
use std::cmp::Reverse;
use std::fs::File;
use std::path::PathBuf;

pub(super) const STATE: &str = ".packpilot";
pub(super) const DIAGNOSTICS_STATE: &str = ".packpilot-diagnostics";
const JOURNAL_LIMIT: u64 = ((3 * COUNT_LIMIT) * (PATH_LIMIT + 3) + 4096) as u64;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    spec: Spec,
    from: Option<String>,
    to: String,
}

impl Journal {
    fn read(path: &Path) -> Result<Self> {
        let body = text_file(&path.join("journal.json"), JOURNAL_LIMIT)?;
        let journal: Self = serde_json::from_str(&body).context("Invalid update journal")?;
        journal
            .spec
            .validate()
            .context("Invalid journal specification")?;
        ensure!(
            journal.from.as_deref().is_none_or(valid_version) && valid_version(&journal.to),
            "Invalid journal version"
        );
        Ok(journal)
    }

    fn write(&self, path: &Path) -> Result<()> {
        let mut file = File::create_new(path.join("journal.json"))?;
        serde_json::to_writer(&mut file, self)?;
        file.sync_all()?;
        Ok(())
    }
}

fn state_dir(addons: &Path, state: &str) -> Result<Option<PathBuf>> {
    directory(addons)?;
    let dir = addons.join(state);
    if metadata(&dir)?.is_none() {
        return Ok(None);
    }
    directory(&dir)?;
    Ok(Some(dir))
}

fn lock(addons: &Path, state: &str) -> Result<(File, PathBuf)> {
    let dir = addons.join(state);
    if state_dir(addons, state)?.is_none() {
        match fs::create_dir(&dir) {
            Ok(()) => (),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => directory(&dir)?,
            Err(error) => return Err(error.into()),
        }
    }
    let path = dir.join("lock");
    metadata(&path)?;
    let lock = File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)?;
    lock.try_lock().context("Another update is in progress")?;
    Ok((lock, dir))
}

pub fn pending(addons: &Path) -> bool {
    pending_in(addons, STATE)
}

pub fn diagnostics_pending(addons: &Path) -> bool {
    pending_in(addons, DIAGNOSTICS_STATE)
}

fn pending_in(addons: &Path, state: &str) -> bool {
    state_dir(addons, state)
        .ok()
        .flatten()
        .is_some_and(|dir| dir.join("pending").symlink_metadata().is_ok())
}

pub(super) fn check_pending(addons: &Path, state: &str) -> Result<()> {
    if let Some(dir) = state_dir(addons, state)? {
        ensure!(
            metadata(&dir.join("pending"))?.is_none(),
            "Interrupted update. Recover before continuing."
        );
    }
    Ok(())
}

fn numbered_entries(dir: &Path, prefix: &str) -> Result<Vec<u64>> {
    let mut numbers = Vec::new();
    for entry in fs::read_dir(dir)? {
        let name = entry?.file_name();
        if let Some(suffix) = name.to_str().and_then(|s| s.strip_prefix(prefix)) {
            if let Ok(number) = suffix.parse::<u64>() {
                if number > 0 && suffix == number.to_string() {
                    numbers.push(number);
                }
            }
        }
    }
    Ok(numbers)
}

fn next(dir: &Path, prefix: &str) -> Result<PathBuf> {
    let n = numbered_entries(dir, prefix)?
        .into_iter()
        .max()
        .unwrap_or_default()
        .checked_add(1)
        .context("Too many revisions")?;
    Ok(dir.join(format!("{prefix}{n}")))
}

fn backup(spec: &Spec, dir: &Path) -> Result<Option<(PathBuf, String)>> {
    let mut revisions = numbered_entries(dir, "revision-")?;
    revisions.sort_unstable_by_key(|number| Reverse(*number));
    for number in revisions {
        let revision = dir.join(format!("revision-{number}"));
        directory(&revision)?;
        let journal = Journal::read(&revision)?;
        if journal.spec == *spec {
            let path = revision.join("before");
            let version = journal.from.context("Missing backup version in journal")?;
            check_transaction_tree(spec, &path)?;
            return Ok(Some((path, version)));
        }
    }
    Ok(None)
}

pub fn backup_version(spec: &Spec, addons: &Path) -> Result<Option<String>> {
    spec.validate()?;
    check_pending(addons, STATE)?;
    if let Some(dir) = state_dir(addons, STATE)? {
        if let Some((path, version)) = backup(spec, &dir)? {
            ensure!(
                Inventory::read(spec, &path)?.version.as_deref() == Some(&version),
                "Backup version changed"
            );
            return Ok(Some(version));
        }
    }
    Ok(None)
}

fn check_transaction_tree(spec: &Spec, root: &Path) -> Result<()> {
    directory(root)?;
    for entry in fs::read_dir(root)? {
        let name = entry?.file_name();
        ensure!(
            spec.modules.iter().any(|module| name == module.as_str()),
            "Unexpected module in {}: {}",
            root.display(),
            name.to_string_lossy()
        );
    }
    Ok(())
}

fn move_dir(source: &Path, dest: &Path) -> Result<()> {
    directory(source)?;
    ensure!(
        metadata(dest)?.is_none(),
        "Destination occupied: {}",
        dest.display()
    );
    fs::rename(source, dest)
        .with_context(|| format!("Moving {} to {}", source.display(), dest.display()))
}

// The only possible per-module states during an upgrade are
// (live=old, after=new), (before=old, after=new), (before=old, live=new).
// A first install has no old tree. Validate the entire interrupted transaction
// before moving anything, then reverse the same renames. Retrying is safe.
fn rollback(spec: &Spec, addons: &Path, dir: &Path) -> Result<()> {
    let pending = dir.join("pending");
    if metadata(&pending)?.is_none() {
        return Ok(());
    }
    directory(&pending)?;
    let journal = Journal::read(&pending)?;
    ensure!(
        journal.spec == *spec,
        "Interrupted update has a different specification"
    );
    let before = pending.join("before");
    let after = pending.join("after");
    check_transaction_tree(spec, &before)?;
    check_transaction_tree(spec, &after)?;
    let mut old = Inventory::default();
    let mut new = Inventory::default();
    let mut moves = Vec::new();
    for name in &spec.modules {
        let saved = metadata(&before.join(name))?.is_some();
        let staged = metadata(&after.join(name))?.is_some();
        let live = metadata(&addons.join(name))?.is_some();
        let live_path = addons.join(name);
        match (journal.from.is_none(), saved, staged, live) {
            (true, false, true, false) => new.module(spec, &after, name)?,
            (true, false, false, true) => {
                new.module(spec, addons, name)?;
                moves.push((live_path, after.join(name)));
            }
            (false, false, true, true) => {
                old.module(spec, addons, name)?;
                new.module(spec, &after, name)?;
            }
            (false, true, true, false) => {
                old.module(spec, &before, name)?;
                new.module(spec, &after, name)?;
                moves.push((before.join(name), live_path));
            }
            (false, true, false, true) => {
                old.module(spec, &before, name)?;
                new.module(spec, addons, name)?;
                moves.push((live_path.clone(), after.join(name)));
                moves.push((before.join(name), live_path));
            }
            _ => bail!("Unexpected transaction state for {name}"),
        }
    }
    ensure!(
        old.version == journal.from && new.version.as_deref() == Some(&journal.to),
        "Transaction versions changed. Manual inspection required."
    );
    for (source, dest) in moves {
        move_dir(&source, &dest)?;
    }
    move_dir(&pending, &next(dir, "recovered-")?)
}

pub fn recover(spec: &Spec, addons: &Path) -> Result<()> {
    spec.validate()?;
    let (_lock, dir) = lock(addons, STATE)?;
    rollback(spec, addons, &dir)
}

/// Prepare both the journal and the complete candidate on the destination
/// volume. The final pending -> revision rename is the commit point.
fn replace(
    spec: &Spec,
    addons: &Path,
    dir: &Path,
    expected: &str,
    before_swap: impl FnOnce() -> Result<()>,
    prepare: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    let current = Inventory::read(spec, addons)?.version;
    let stage = tempfile::Builder::new()
        .prefix("staging-")
        .tempdir_in(dir)?;
    let after = stage.path().join("after");
    fs::create_dir(&after)?;
    fs::create_dir(stage.path().join("before"))?;
    prepare(&after)?;
    check_transaction_tree(spec, &after)?;
    ensure!(
        Inventory::read(spec, &after)?.version.as_deref() == Some(expected),
        "Wrong package version"
    );
    ensure!(
        Inventory::read(spec, addons)?.version == current,
        "Installation changed during staging"
    );
    Journal {
        spec: spec.clone(),
        from: current.clone(),
        to: expected.to_owned(),
    }
    .write(stage.path())?;

    let pending = dir.join("pending");
    let revision = next(
        dir,
        if current.is_some() {
            "revision-"
        } else {
            "initial-"
        },
    )?;
    // The game can launch while a large archive is being extracted.
    before_swap()?;
    move_dir(stage.path(), &pending)?;
    let _ = stage.keep();
    let apply = || -> Result<()> {
        for name in &spec.modules {
            let dest = addons.join(name);
            if current.is_some() {
                move_dir(&dest, &pending.join("before").join(name))?;
            }
            move_dir(&pending.join("after").join(name), &dest)?;
        }
        move_dir(&pending, &revision)
    };
    if let Err(error) = apply() {
        if let Err(recovery) = rollback(spec, addons, dir) {
            bail!("Update failed ({error:#}). Recovery still required: {recovery:#}");
        }
        return Err(error.context("Update rolled back"));
    }
    Ok(())
}

/// The caller verifies the signed release and checks the game is closed.
pub fn install(spec: &Spec, addons: &Path, zip: &Path, expected_version: &str) -> Result<()> {
    install_guarded(spec, addons, zip, expected_version, || Ok(()))
}

pub fn install_guarded(
    spec: &Spec,
    addons: &Path,
    zip: &Path,
    expected_version: &str,
    before_swap: impl FnOnce() -> Result<()>,
) -> Result<()> {
    install_in(spec, addons, zip, expected_version, STATE, before_swap)
}

pub fn install_diagnostics_guarded(
    spec: &Spec,
    addons: &Path,
    zip: &Path,
    expected_version: &str,
    before_swap: impl FnOnce() -> Result<()>,
) -> Result<()> {
    spec.validate_diagnostics()?;
    install_in(
        spec,
        addons,
        zip,
        expected_version,
        DIAGNOSTICS_STATE,
        before_swap,
    )
}

fn install_in(
    spec: &Spec,
    addons: &Path,
    zip: &Path,
    expected_version: &str,
    state: &str,
    before_swap: impl FnOnce() -> Result<()>,
) -> Result<()> {
    spec.validate()?;
    ensure!(valid_version(expected_version), "Invalid package version");
    let (_lock, dir) = lock(addons, state)?;
    rollback(spec, addons, &dir)?;
    replace(spec, addons, &dir, expected_version, before_swap, |out| {
        archive::unpack(spec, zip, out)
    })
}

/// A restore is itself reversible. Historical revisions stay intact.
pub fn restore(spec: &Spec, addons: &Path) -> Result<()> {
    restore_guarded(spec, addons, || Ok(()))
}

pub fn restore_guarded(
    spec: &Spec,
    addons: &Path,
    before_swap: impl FnOnce() -> Result<()>,
) -> Result<()> {
    spec.validate()?;
    let (_lock, dir) = lock(addons, STATE)?;
    rollback(spec, addons, &dir)?;
    let (path, version) = backup(spec, &dir)?.context("No previous version")?;
    let inventory = Inventory::read(spec, &path)?;
    ensure!(
        inventory.version.as_deref() == Some(&version),
        "Backup version changed"
    );
    replace(spec, addons, &dir, &version, before_swap, |out| {
        for directory in inventory.directories {
            fs::create_dir_all(out.join(directory))?;
        }
        for (name, size) in inventory.files {
            let dest = out.join(&name);
            fs::create_dir_all(dest.parent().unwrap())?;
            ensure!(fs::copy(path.join(name), &dest)? == size, "Backup changed");
        }
        Ok(())
    })
}
