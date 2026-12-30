//! Requests from our Explorer extension. Only explicit archive paths grant access.
use super::Access;
use serde::Serialize;
use std::{ffi::OsString, path::PathBuf, sync::Mutex};
use tauri::State;

#[derive(Default)]
pub struct PendingShell(pub Mutex<Option<Vec<OsString>>>);

#[derive(Serialize)]
pub struct ShellRequest {
    action: String,
    path: String,
    parent: String,
    name: String,
}

fn parse(args: &[OsString]) -> Result<Option<ShellRequest>, String> {
    if args.is_empty() {
        return Ok(None);
    }
    if args.len() != 4 || args[0] != "--shell-action" || args[2] != "--" {
        return Err("Invalid BitPack Explorer command.".into());
    }
    let action = args[1].to_str().ok_or("Invalid Explorer action.")?;
    if !["open", "extract-dialog", "extract-folder", "extract-here"].contains(&action) {
        return Err("Unsupported Explorer action.".into());
    }
    let path = PathBuf::from(&args[3])
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !path.is_file() {
        return Err("Choose one archive file in Explorer.".into());
    }
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("Invalid archive name.")?;
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ![
        "zip", "7z", "tar", "gz", "gzip", "bz2", "xz", "tgz", "tbz", "tbz2", "txz", "jar", "war",
        "apk", "epub", "cbz", "zst", "tzst", "lz4",
    ]
    .contains(&extension.as_str())
    {
        return Err("This archive type is not supported by BitPack.".into());
    }
    Ok(Some(ShellRequest {
        action: action.into(),
        name: name.into(),
        parent: path
            .parent()
            .ok_or("Archive has no parent folder.")?
            .to_string_lossy()
            .into_owned(),
        path: path.to_string_lossy().into_owned(),
    }))
}

#[tauri::command]
pub fn shell_request(
    pending: State<'_, PendingShell>,
    access: State<'_, Access>,
) -> Result<Option<ShellRequest>, String> {
    let args = pending
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .take()
        .unwrap_or_default();
    let request = parse(&args)?;
    if let Some(request) = &request {
        access.grant(PathBuf::from(&request.parent))?;
    }
    Ok(request)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn arguments(action: &str, path: &std::path::Path) -> Vec<OsString> {
        vec![
            "--shell-action".into(),
            action.into(),
            "--".into(),
            path.into(),
        ]
    }
    #[test]
    fn parses_only_explicit_supported_actions_and_preserves_literal_paths() {
        let folder = std::env::temp_dir().join(format!("bitpack-shell-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("files & notes \u{00f1}.zip");
        std::fs::write(&path, b"fixture").unwrap();
        for action in ["open", "extract-dialog", "extract-folder", "extract-here"] {
            let request = parse(&arguments(action, &path)).unwrap().unwrap();
            assert_eq!(request.action, action);
            assert_eq!(PathBuf::from(request.path), path.canonicalize().unwrap());
        }
        assert!(parse(&arguments("delete", &path)).is_err());
        assert!(parse(&arguments("open", &folder)).is_err());
        let unsupported = folder.join("file.txt");
        std::fs::write(&unsupported, b"fixture").unwrap();
        assert!(parse(&arguments("open", &unsupported)).is_err());
        assert!(parse(&["--shell-action".into()]).is_err());
        assert!(parse(&[]).unwrap().is_none());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(unsupported).unwrap();
        std::fs::remove_dir(folder).unwrap();
    }
}
