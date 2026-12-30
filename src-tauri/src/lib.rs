mod commands;
mod startup;
#[cfg(desktop)]
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    startup::initialize();
    let pending = commands::shell::PendingShell::default();
    #[cfg(desktop)]
    if let Ok(mut args) = pending.0.lock() {
        *args = Some(std::env::args_os().skip(1).collect());
    }
    let result = tauri::Builder::default()
        .manage(pending)
        .manage(commands::Access::default())
        .manage(commands::Job::default())
        .manage(bitpack_engine::credentials::Credentials::default())
        .plugin(tauri_plugin_dialog::init())
        .on_page_load(|_, _| startup::record("WebView page-load event"))
        .setup(|_app| {
            startup::record("Native application setup reached");
            #[cfg(desktop)]
            {
                let window = _app
                    .get_webview_window("main")
                    .ok_or("Main window was not created")?;
                if let Err(error) = window.center() {
                    startup::record(&format!("Unable to center the main window: {error}"));
                }
                window.show()?;
                if let Err(error) = window.set_focus() {
                    startup::record(&format!("Unable to focus the main window: {error}"));
                }
                startup::record(&format!(
                    "Main window initialized; visible={:?}",
                    window.is_visible()
                ));
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::home,
            commands::shell::shell_request,
            commands::pick_folder,
            commands::directory,
            commands::file_moves::move_items,
            commands::terminal::open_terminal,
            commands::archive_entries,
            commands::format_capabilities,
            commands::credentials::credential_put,
            commands::credentials::credential_labels,
            commands::credentials::credential_remove,
            commands::operate,
            commands::cancel,
            startup::frontend_ready
        ])
        .run(tauri::generate_context!());
    if let Err(error) = result {
        startup::record(&format!("Application startup failed: {error}"));
        eprintln!("BitPack could not start: {error}");
        std::process::exit(1);
    }
}
