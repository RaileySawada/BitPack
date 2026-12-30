use crate::{Error, Result, archives, jobs::Control, options::CompressionOptions};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const METADATA_WARNING: &str = "Conversion preserves paths, regular file contents and empty directories. Timestamps, original permissions, archive comments and format-specific metadata are not preserved.";
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversionReport {
    pub entries: usize,
    pub source_retained: bool,
    pub metadata_warning: &'static str,
}

pub struct ConversionRequest<'a> {
    pub source: &'a Path,
    pub output: &'a Path,
    pub compression: &'a CompressionOptions,
    pub source_password: Option<&'a str>,
    pub output_password: Option<&'a str>,
    pub allow_decrypt: bool,
    pub allow_metadata_loss: bool,
}

pub fn convert(
    request: ConversionRequest<'_>,
    control: &mut Control<'_>,
) -> Result<ConversionReport> {
    let ConversionRequest {
        source,
        output,
        compression,
        source_password,
        output_password,
        allow_decrypt,
        allow_metadata_loss,
    } = request;
    if !allow_metadata_loss {
        return Err(Error::Invalid(METADATA_WARNING.into()));
    }
    if source_password.is_some() && output_password.is_none() && !allow_decrypt {
        return Err(Error::Invalid("Choose an output password or explicitly allow unencrypted output. Encryption is never silently removed.".into()));
    }
    compression.validate(output, output_password.is_some())?;
    if fs::symlink_metadata(output).is_ok() {
        return Err(Error::Invalid("Conversion output already exists.".into()));
    }
    control.check()?;
    let entries = archives::list_with_password(source, source_password)?;
    let bytes = entries.iter().try_fold(0_u64, |total, entry| {
        total
            .checked_add(entry.size)
            .ok_or_else(|| Error::Invalid("Archive size overflow.".into()))
    })?;
    if bytes > 20 * 1024 * 1024 * 1024 {
        return Err(Error::Invalid(
            "Conversion exceeds the 20 GiB temporary-output limit.".into(),
        ));
    }
    let parent = output
        .parent()
        .ok_or_else(|| Error::Invalid("Destination needs a parent.".into()))?
        .canonicalize()?;
    // Stage once because the current archive writers need seekable source files.
    // Reserve an upper estimate for staging plus the new archive; disk-full
    // errors during streaming still clean the unpublished temporary outputs.
    let required = bytes
        .checked_mul(2)
        .and_then(|n| n.checked_add(128 * 1024 * 1024))
        .ok_or_else(|| Error::Invalid("Temporary-space estimate overflow.".into()))?;
    if fs4::available_space(&parent)? < required {
        return Err(Error::Invalid(format!(
            "Conversion needs approximately {required} free bytes for private staging and output."
        )));
    }
    let temporary = tempfile::tempdir_in(parent)?;
    let contents = temporary.path().join("contents");
    archives::extract_with_password(source, &contents, source_password, control)?;
    let sources: Vec<PathBuf> = fs::read_dir(&contents)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<_>>()?;
    archives::create_configured(&sources, output, compression, output_password, control)?;
    Ok(ConversionReport {
        entries: entries.len(),
        source_retained: true,
        metadata_warning: METADATA_WARNING,
    })
}
