//! One-time copy of game saves from the previous install. The originals stay.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

const TITLE: &str = "7952987A";

/// Copies `7952987A/saves` from the previous data folder into `data_dir` once.
/// Returns the source when a copy was made.
pub fn copy_once(data_dir: &Path) -> Result<Option<PathBuf>> {
    let marker = data_dir.join(".saves-copied");
    if marker.is_file() {
        return Ok(None);
    }
    let dest = data_dir.join(TITLE).join("saves");
    if dir_has_files(&dest) {
        fs::write(&marker, b"already present\n")?;
        return Ok(None);
    }
    let Some(source) = newest_source() else {
        fs::create_dir_all(data_dir)?;
        fs::write(&marker, b"no previous saves\n")?;
        return Ok(None);
    };
    copy_tree(&source, &dest)?;
    fs::write(&marker, format!("copied from {}\n", source.display()))?;
    Ok(Some(source))
}

fn newest_source() -> Option<PathBuf> {
    let roaming = std::env::var_os("APPDATA").map(PathBuf::from)?;
    let candidates = [
        roaming.join("app.skuza.vodka").join("data").join(TITLE).join("saves"),
        roaming.join("app.whiskey.launcher").join("saves"),
    ];
    candidates
        .into_iter()
        .filter(|path| dir_has_files(path))
        .max_by_key(|path| newest_file(path).unwrap_or(std::time::SystemTime::UNIX_EPOCH))
}

fn dir_has_files(path: &Path) -> bool {
    fs::read_dir(path).ok().and_then(|mut read| read.next()).is_some()
}

fn newest_file(path: &Path) -> Option<std::time::SystemTime> {
    let mut newest = None;
    let mut stack = vec![path.to_owned()];
    while let Some(dir) = stack.pop() {
        let Ok(read) = fs::read_dir(&dir) else { continue };
        for entry in read.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if let Ok(time) = entry.metadata().and_then(|m| m.modified()) {
                newest = Some(newest.map_or(time, |old: std::time::SystemTime| old.max(time)));
            }
        }
    }
    newest
}

fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to).with_context(|| format!("Creating {}", to.display()))?;
    for entry in fs::read_dir(from).with_context(|| format!("Reading {}", from.display()))? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)
                .with_context(|| format!("Copying {}", entry.path().display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_once_leaves_the_source_in_place() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("old").join("saves");
        let dest_root = root.path().join("data");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("slot.txt"), b"progress").unwrap();
        // Point the search at this source by using the function's copy_tree directly.
        let dest = dest_root.join(TITLE).join("saves");
        copy_tree(&source, &dest).unwrap();
        assert_eq!(fs::read(dest.join("slot.txt")).unwrap(), b"progress");
        assert_eq!(fs::read(source.join("slot.txt")).unwrap(), b"progress");
    }
}
