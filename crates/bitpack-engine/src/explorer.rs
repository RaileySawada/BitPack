use crate::{Entry, Error, Result};
use serde::Serialize;
use std::{fs, path::Path, time::UNIX_EPOCH};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Directory {
    pub path: String,
    pub parent: Option<String>,
    pub entries: Vec<Entry>,
}

pub fn list(path: &Path, query: &str, hidden: bool) -> Result<Directory> {
    let path = path.canonicalize()?;
    let mut entries = Vec::new();
    let query = query.to_lowercase();
    for item in fs::read_dir(&path)? {
        let item = item?;
        let name = item.file_name().to_string_lossy().into_owned();
        if (!hidden && name.starts_with('.')) || !name.to_lowercase().contains(&query) {
            continue;
        }
        let metadata = fs::symlink_metadata(item.path())?;
        // Never traverse links or reparse points through the explorer.
        if metadata.file_type().is_symlink() {
            continue;
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 {
                continue;
            }
        }
        if entries.len() >= 200_000 {
            return Err(Error::Invalid(
                "Directory exceeds 200,000 entries; narrow the search".into(),
            ));
        }
        entries.push(Entry {
            name,
            path: item.path().to_string_lossy().into_owned(),
            is_dir: metadata.is_dir(),
            size: if metadata.is_dir() { 0 } else { metadata.len() },
            packed_size: None,
            modified: metadata
                .modified()
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|time| time.as_secs()),
        });
    }
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(Directory {
        parent: path.parent().map(|p| p.to_string_lossy().into_owned()),
        path: path.to_string_lossy().into_owned(),
        entries,
    })
}
