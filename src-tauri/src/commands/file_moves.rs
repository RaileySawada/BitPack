use super::{Access, Job, RunningGuard};
use bitpack_engine::file_moves::{self, MoveResult};
use std::sync::atomic::Ordering;
use tauri::State;

#[tauri::command]
pub async fn move_items(
    sources: Vec<String>,
    destination: String,
    access: State<'_, Access>,
    job: State<'_, Job>,
) -> Result<MoveResult, String> {
    let destination = access.check(&destination, false)?;
    let mut checked = Vec::with_capacity(sources.len());
    for source in sources {
        let metadata = std::fs::symlink_metadata(&source).map_err(|error| error.to_string())?;
        if metadata.is_symlink() {
            return Err("Moving symbolic links is not supported.".into());
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 {
                return Err("Moving reparse points is not supported.".into());
            }
        }
        let source = access.check(&source, false)?;
        let parent = source.parent().ok_or("A drive root cannot be moved.")?;
        access.check(&parent.to_string_lossy(), false)?;
        checked.push(source);
    }
    if job
        .running
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return Err("Wait for the running file or archive operation to finish.".into());
    }
    let running = job.running.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = RunningGuard(running);
        file_moves::move_items(&checked, &destination).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}
