use bitpack_engine::{
    Entry, archives as archive, explorer,
    jobs::{Control, Progress},
};
pub mod credentials;
pub mod file_moves;
pub mod shell;
pub mod terminal;
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use tauri::{Emitter, Manager, State};
#[cfg(desktop)]
use tauri_plugin_dialog::DialogExt;

#[derive(Default)]
pub struct Access(Mutex<Vec<PathBuf>>);
#[tauri::command]
pub fn format_capabilities() -> Vec<bitpack_engine::formats::Capabilities> {
    bitpack_engine::formats::registry()
}
#[derive(Default)]
pub struct Job {
    running: Arc<AtomicBool>,
    cancelled: Arc<AtomicBool>,
}
impl Access {
    fn grant(&self, path: PathBuf) -> Result<String, String> {
        let path = path.canonicalize().map_err(|e| e.to_string())?;
        self.0.lock().map_err(|e| e.to_string())?.push(path.clone());
        Ok(path.to_string_lossy().into_owned())
    }
    fn check(&self, path: &str, new: bool) -> Result<PathBuf, String> {
        let path = PathBuf::from(path);
        let checked = if new {
            let name = path
                .file_name()
                .and_then(|v| v.to_str())
                .ok_or("Invalid destination")?;
            bitpack_engine::security::safe_relative(name).map_err(|e| e.to_string())?;
            path.parent()
                .ok_or("Missing parent")?
                .canonicalize()
                .map_err(|e| e.to_string())?
                .join(name)
        } else {
            path.canonicalize().map_err(|e| e.to_string())?
        };
        if !self
            .0
            .lock()
            .map_err(|e| e.to_string())?
            .iter()
            .any(|root| checked.starts_with(root))
        {
            return Err("Folder access has not been granted. Use Open folder first.".into());
        }
        Ok(checked)
    }
}
#[tauri::command]
// Mobile path resolution calls Android plugins, so it must run off the UI thread.
pub async fn home(app: tauri::AppHandle, access: State<'_, Access>) -> Result<String, String> {
    #[cfg(desktop)]
    let path = app.path().home_dir().map_err(|e| e.to_string())?;
    #[cfg(mobile)]
    let path = {
        // Shared storage requires SAF. Start in a dedicated private workspace.
        let path = app
            .path()
            .app_local_data_dir()
            .map_err(|e| e.to_string())?
            .join("files")
            .join("BitPack");
        std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
        path
    };
    access.grant(path)
}
#[cfg(desktop)]
#[tauri::command]
pub async fn pick_folder(app: tauri::AppHandle) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .blocking_pick_folder()
            .map(|path| {
                app.state::<Access>()
                    .grant(path.into_path().map_err(|e| e.to_string())?)
            })
            .transpose()
    })
    .await
    .map_err(|e| e.to_string())?
}
#[cfg(mobile)]
#[tauri::command]
pub async fn pick_folder() -> Result<Option<String>, String> {
    Err("Shared-storage folders require Android SAF integration, which is not available yet. This build uses the private BitPack workspace.".into())
}
#[tauri::command]
pub async fn directory(
    path: String,
    query: String,
    hidden: bool,
    access: State<'_, Access>,
) -> Result<explorer::Directory, String> {
    let path = access.check(&path, false)?;
    tauri::async_runtime::spawn_blocking(move || {
        explorer::list(&path, &query, hidden).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn archive_entries(
    path: String,
    credential_id: Option<String>,
    vault: State<'_, bitpack_engine::credentials::Credentials>,
    access: State<'_, Access>,
) -> Result<Vec<Entry>, String> {
    let path = access.check(&path, false)?;
    let password = credential_id
        .as_deref()
        .map(|id| vault.get(id))
        .transpose()
        .map_err(|error| error.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        archive::list_with_password(&path, password.as_ref().map(|value| value.as_str()))
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}
struct RunningGuard(Arc<AtomicBool>);
impl Drop for RunningGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConversionSettings {
    source_credential_id: Option<String>,
    #[serde(default)]
    allow_decrypt: bool,
    #[serde(default)]
    allow_metadata_loss: bool,
}
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OperationRequest {
    kind: String,
    sources: Vec<String>,
    destination: String,
    level: i64,
    options: Option<bitpack_engine::options::CompressionOptions>,
    credential_id: Option<String>,
    conversion: Option<ConversionSettings>,
}
#[tauri::command]
pub async fn operate(
    app: tauri::AppHandle,
    request: OperationRequest,
    vault: State<'_, bitpack_engine::credentials::Credentials>,
    access: State<'_, Access>,
    job: State<'_, Job>,
) -> Result<(), String> {
    let OperationRequest {
        kind,
        sources,
        destination,
        level,
        options,
        credential_id,
        conversion,
    } = request;
    if !matches!(
        kind.as_str(),
        "create" | "convert" | "extract" | "extractHere" | "test"
    ) {
        return Err("Unsupported operation".into());
    }
    if sources.is_empty() {
        return Err("Select at least one source".into());
    }
    if kind != "create" && sources.len() != 1 {
        return Err("Select one archive for this operation.".into());
    }
    let sources: Vec<PathBuf> = sources
        .iter()
        .map(|path| access.check(path, false))
        .collect::<Result<_, _>>()?;
    let output = if kind == "test" {
        PathBuf::new()
    } else if kind == "extractHere" {
        access.check(&destination, false)?
    } else {
        access.check(&destination, true)?
    };
    let password = credential_id
        .as_deref()
        .map(|id| vault.get(id))
        .transpose()
        .map_err(|error| error.to_string())?;
    let options =
        options.unwrap_or_else(|| bitpack_engine::options::CompressionOptions::for_level(level));
    let source_password = conversion
        .as_ref()
        .and_then(|settings| settings.source_credential_id.as_deref())
        .map(|id| vault.get(id))
        .transpose()
        .map_err(|error| error.to_string())?;

    if job
        .running
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return Err("Another archive operation is running".into());
    }
    job.cancelled.store(false, Ordering::Release);
    let running = job.running.clone();
    let cancelled = job.cancelled.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = RunningGuard(running);
        let notify = |progress: Progress| {
            let _ = app.emit("archive-progress", progress);
        };
        let mut control = Control::new(&cancelled, &notify);
        let password = password.as_ref().map(|value| value.as_str());
        match kind.as_str() {
            "convert" => {
                let settings =
                    conversion.ok_or_else(|| "Conversion settings are missing.".to_string())?;
                bitpack_engine::conversion::convert(
                    bitpack_engine::conversion::ConversionRequest {
                        source: &sources[0],
                        output: &output,
                        compression: &options,
                        source_password: source_password.as_ref().map(|value| value.as_str()),
                        output_password: password,
                        allow_decrypt: settings.allow_decrypt,
                        allow_metadata_loss: settings.allow_metadata_loss,
                    },
                    &mut control,
                )
                .map(|_| ())
            }
            "create" => {
                archive::create_configured(&sources, &output, &options, password, &mut control)
            }
            "extract" => {
                archive::extract_with_password(&sources[0], &output, password, &mut control)
            }
            "extractHere" => {
                archive::extract_here_with_password(&sources[0], &output, password, &mut control)
            }
            _ => archive::test_with_password(&sources[0], password, &mut control),
        }
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub fn cancel(job: State<'_, Job>) {
    job.cancelled.store(true, Ordering::Release);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn access_requires_a_grant_and_rejects_parent_escape() {
        let access = Access::default();
        let current = std::env::current_dir().unwrap().canonicalize().unwrap();
        let current_name = current.to_string_lossy();
        assert!(access.check(&current_name, false).is_err());
        access.grant(current.clone()).unwrap();
        assert!(access.check(&current_name, false).is_ok());
        assert!(
            access
                .check(&current.join("new.zip").to_string_lossy(), true)
                .is_ok()
        );
        let parent = current.parent().unwrap();
        assert!(access.check(&parent.to_string_lossy(), false).is_err());
        assert!(
            access
                .check(&parent.join("escape.zip").to_string_lossy(), true)
                .is_err()
        );
    }
}
