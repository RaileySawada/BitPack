pub mod archive;
pub mod archives;
pub mod conversion;
pub mod credentials;
pub mod explorer;
pub mod file_moves;
pub mod formats;
pub mod jobs;
pub mod options;
mod sampling;
pub mod security;

use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Invalid(String),
    #[error("Filesystem: {0}")]
    Io(#[from] std::io::Error),
    #[error("Archive: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("Operation cancelled")]
    Cancelled,
    #[error("PASSWORD_REQUIRED: This archive needs a password.")]
    PasswordRequired,
    #[error("INVALID_PASSWORD: Incorrect password or damaged encrypted archive.")]
    InvalidPassword,
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub packed_size: Option<u64>,
    pub modified: Option<u64>,
}
