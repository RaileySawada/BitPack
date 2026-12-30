//! Small, per-launch diagnostics for startup problems in windowless release builds.
use std::{
    fs::{File, OpenOptions},
    io::Write,
    sync::{Mutex, OnceLock},
    time::SystemTime,
};

static LOG: OnceLock<Mutex<File>> = OnceLock::new();

pub fn initialize() {
    let path = std::env::temp_dir().join(format!("bitpack-startup-{}.log", std::process::id()));
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(file) => {
            let _ = LOG.set(Mutex::new(file));
        }
        Err(error) => eprintln!("Unable to create BitPack startup log: {error}"),
    }
    record("Starting BitPack");
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |information| {
        record("An unexpected Rust panic occurred; startup or operation failed");
        previous_hook(information);
    }));
}

pub fn record(message: &str) {
    if let Some(log) = LOG.get() {
        match log.lock() {
            Ok(mut file) => {
                if let Err(error) = writeln!(file, "{:?} {message}", SystemTime::now()) {
                    eprintln!("Unable to write BitPack startup log: {error}");
                }
            }
            Err(error) => eprintln!("Unable to lock BitPack startup log: {error}"),
        }
    }
}

#[tauri::command]
pub fn frontend_ready() {
    record("React interface mounted");
}
