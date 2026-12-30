use super::*;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};

const ARCHIVE_LIMIT: u64 = 64 * 1024 * 1024;

pub(super) fn package_path(spec: &Spec, path: &str) -> Result<()> {
    let (module, file) = path.split_once('/').context("Expected module/file")?;
    ensure!(
        spec.modules.iter().any(|name| name == module),
        "Unexpected module: {module}"
    );
    let extension = file.rsplit('.').next().unwrap().to_ascii_lowercase();
    ensure!(
        matches!(
            extension.as_str(),
            "lua" | "png" | "xml" | "ttf" | "txt" | "textile"
        ) || file == format!("{module}.toc"),
        "Unexpected file: {path}"
    );
    Ok(())
}

/// Package the specified release modules in stable path order.
pub fn pack(spec: &Spec, deployed: &Path, zip: &Path) -> Result<String> {
    spec.validate()?;
    let inventory = Inventory::read(spec, deployed)?;
    let version = inventory.version.context("No deployed modules")?;
    let parent = zip
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    let mut archive = ZipWriter::new(temp.as_file_mut());
    for (name, size) in inventory.files {
        if name.ends_with("/.DS_Store") {
            continue;
        }
        package_path(spec, &name)?;
        archive.start_file(&name, SimpleFileOptions::default())?;
        let source = File::open(deployed.join(&name))?;
        ensure!(
            io::copy(&mut source.take(size + 1), &mut archive)? == size,
            "Changed during packaging: {name}"
        );
    }
    let file = archive.finish()?;
    ensure!(
        file.metadata()?.len() <= ARCHIVE_LIMIT,
        "Package exceeds 64 MiB"
    );
    file.sync_all()?;
    temp.persist_noclobber(zip)?;
    Ok(version)
}

pub(super) fn unpack(spec: &Spec, zip: &Path, out: &Path) -> Result<()> {
    ensure!(
        metadata(zip)?.is_some_and(|m| m.is_file() && m.len() <= ARCHIVE_LIMIT),
        "Missing package or package exceeds 64 MiB"
    );
    let mut file = File::open(zip)?;
    // Our writer uses classic, single-disk ZIPs without a comment. Bound the
    // entry count before indexing and detect names collapsed by ZipArchive.
    file.seek(SeekFrom::End(-22))?;
    let mut end = [0; 22];
    file.read_exact(&mut end)?;
    let count = u16::from_le_bytes([end[10], end[11]]) as usize;
    ensure!(
        end[..8] == *b"PK\x05\x06\0\0\0\0"
            && end[8..10] == end[10..12]
            && end[20..] == [0, 0]
            && (spec.modules.len()..=COUNT_LIMIT).contains(&count),
        "Invalid ZIP directory"
    );
    let mut archive = ZipArchive::new(file)?;
    ensure!(
        archive.len() == count && archive.offset() == 0 && !archive.has_overlapping_files()?,
        "Duplicate or overlapping ZIP entries"
    );
    let mut inventory = Inventory::default();
    for index in 0..count {
        let entry = archive.by_index(index)?;
        let name = entry.name();
        let size = entry.size();
        ensure!(
            entry.name_raw() == name.as_bytes() && !entry.is_symlink() && !entry.encrypted(),
            "Invalid ZIP entry: {name}"
        );
        let mode = entry.unix_mode().unwrap_or_default() & 0o170000;
        if let Some(dir) = name.strip_suffix('/') {
            let module = dir.split('/').next().unwrap();
            ensure!(
                spec.modules.iter().any(|name| name == module)
                    && size == 0
                    && matches!(mode, 0 | 0o040000),
                "Invalid ZIP directory: {name}"
            );
            inventory.record(dir, size)?;
            continue;
        }
        ensure!(
            matches!(mode, 0 | 0o100000),
            "Invalid ZIP file type: {name}"
        );
        inventory.record(name, size)?;
        package_path(spec, name)?;
        let path = out.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        let mut dest = File::create_new(&path)?;
        // A forged uncompressed size must not let the decoder exceed our limit.
        ensure!(
            io::copy(&mut entry.take(size + 1), &mut dest)? == size,
            "ZIP size mismatch"
        );
        dest.sync_all()?;
    }
    Ok(())
}
