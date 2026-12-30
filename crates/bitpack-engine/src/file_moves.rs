use crate::{Error, Result};
use serde::Serialize;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveResult {
    pub moved: Vec<String>,
    pub error: Option<String>,
}

fn ordinary_entry(path: &Path) -> Result<fs::Metadata> {
    let metadata = fs::symlink_metadata(path)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Err(Error::Invalid(
                "Moving links or reparse points is not supported.".into(),
            ));
        }
    }
    if metadata.is_symlink() || (!metadata.is_file() && !metadata.is_dir()) {
        return Err(Error::Invalid(
            "Only regular files and folders can be moved.".into(),
        ));
    }
    Ok(metadata)
}

/// Validate the whole selection before moving anything. Never merge or overwrite.
pub fn plan(sources: &[PathBuf], destination: &Path) -> Result<Vec<(PathBuf, PathBuf)>> {
    if sources.is_empty() {
        return Err(Error::Invalid("Select files or folders to move.".into()));
    }
    if sources.len() > 10_000 {
        return Err(Error::Invalid("Move at most 10,000 items at once.".into()));
    }
    let destination = destination.canonicalize()?;
    if !destination.is_dir() {
        return Err(Error::Invalid("The drop target must be a folder.".into()));
    }
    let mut targets = HashSet::new();
    let mut planned: Vec<(PathBuf, PathBuf)> = Vec::new();
    for source in sources {
        ordinary_entry(source)?;
        let source = source.canonicalize()?;
        if destination.starts_with(&source) {
            return Err(Error::Invalid(
                "A folder cannot be moved into itself or one of its subfolders.".into(),
            ));
        }
        let name = source
            .file_name()
            .ok_or_else(|| Error::Invalid("A drive root cannot be moved.".into()))?;
        let target = destination.join(name);
        if source == target {
            return Err(Error::Invalid(
                "The items are already in that folder.".into(),
            ));
        }
        if !targets.insert(target.to_string_lossy().to_lowercase()) {
            return Err(Error::Invalid(
                "Selected items have conflicting names.".into(),
            ));
        }
        match fs::symlink_metadata(&target) {
            Ok(_) => {
                return Err(Error::Invalid(format!(
                    "{} already exists in the destination. Nothing was moved.",
                    name.to_string_lossy()
                )));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        if planned
            .iter()
            .any(|(other, _)| source.starts_with(other) || other.starts_with(&source))
        {
            return Err(Error::Invalid(
                "Do not select both a folder and its contents for the same move.".into(),
            ));
        }
        planned.push((source, target));
    }
    Ok(planned)
}

#[cfg(windows)]
fn move_without_overwrite(source: &Path, target: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(existing: *const u16, new: *const u16, flags: u32) -> i32;
    }
    let source: Vec<u16> = source.as_os_str().encode_wide().chain(Some(0)).collect();
    let target: Vec<u16> = target.as_os_str().encode_wide().chain(Some(0)).collect();
    // COPY_ALLOWED permits cross-drive files. REPLACE_EXISTING is deliberately absent.
    // Windows does not support cross-drive directories through this operation.
    let result = unsafe { MoveFileExW(source.as_ptr(), target.as_ptr(), 2) };
    if result == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

pub fn move_items(sources: &[PathBuf], destination: &Path) -> Result<MoveResult> {
    let planned = plan(sources, destination)?;
    let mut result = MoveResult {
        moved: Vec::new(),
        error: None,
    };
    for (source, target) in planned {
        #[cfg(windows)]
        let moved = move_without_overwrite(&source, &target);
        #[cfg(not(windows))]
        let moved: std::io::Result<()> = Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "File moves are available on Windows desktop.",
        ));
        if let Err(error) = moved {
            result.error = Some(format!(
                "Could not move {}: {error}. {} item(s) moved. Cross-drive folder moves are not supported.",
                source.display(),
                result.moved.len()
            ));
            break;
        }
        if source.try_exists()? {
            result.error = Some(format!(
                "{} was copied to {}, but Windows could not remove the original. Both copies were kept.",
                source.display(),
                target.display()
            ));
            break;
        }
        result.moved.push(source.to_string_lossy().into_owned());
    }
    Ok(result)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    fn destination_created_after_preflight_is_never_overwritten() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source.txt");
        let target = root.path().join("target.txt");
        fs::write(&source, b"source").unwrap();
        fs::write(&target, b"existing").unwrap();
        assert!(move_without_overwrite(&source, &target).is_err());
        assert_eq!(fs::read(source).unwrap(), b"source");
        assert_eq!(fs::read(target).unwrap(), b"existing");
    }
}
