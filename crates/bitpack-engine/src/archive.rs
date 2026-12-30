use crate::options::CompressionOptions;
use crate::{Entry, Error, Result, jobs::Control, security::safe_relative};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{BufReader, BufWriter, Read, Write},
    path::Path,
};
use zip::{ZipArchive, ZipWriter, write::FileOptions};

const MAX_ENTRIES: usize = 100_000;
const MAX_OUTPUT: u64 = 20 * 1024 * 1024 * 1024;

fn open(path: &Path) -> Result<ZipArchive<BufReader<File>>> {
    let mut file = File::open(path)?;
    let mut magic = [0_u8; 4];
    file.read_exact(&mut magic)?;
    if magic != *b"PK\x03\x04" && magic != *b"PK\x05\x06" {
        return Err(Error::Invalid(
            "Only standard ZIP containers are supported in this build".into(),
        ));
    }
    let archive = ZipArchive::new(BufReader::new(File::open(path)?))?;
    if archive.len() > MAX_ENTRIES {
        return Err(Error::Invalid("Archive entry limit exceeded".into()));
    }
    Ok(archive)
}

pub fn list(path: &Path) -> Result<Vec<Entry>> {
    let mut archive = open(path)?;
    let mut entries = Vec::with_capacity(archive.len());
    for index in 0..archive.len() {
        let file = archive.by_index_raw(index)?;
        entries.push(Entry {
            name: file.name()?.into_owned(),
            path: index.to_string(),
            is_dir: file.is_dir(),
            size: file.size(),
            packed_size: Some(file.compressed_size()),
            modified: None,
        });
    }
    Ok(entries)
}

pub fn test(path: &Path, control: &mut Control<'_>) -> Result<()> {
    test_with_password(path, None, control)
}
pub fn test_with_password(
    path: &Path,
    password: Option<&str>,
    control: &mut Control<'_>,
) -> Result<()> {
    let mut archive = open(path)?;
    let mut remaining = MAX_OUTPUT;
    for index in 0..archive.len() {
        let mut file = decrypted(&mut archive, index, password)?;
        let name = file.name()?.into_owned();
        let bytes = control.copy(&mut file, &mut std::io::sink(), &name, remaining)?;
        remaining -= bytes;
    }
    Ok(())
}

fn add(
    writer: &mut ZipWriter<BufWriter<&mut File>>,
    source: &Path,
    name: &str,
    settings: &CompressionOptions,
    password: Option<&str>,
    control: &mut Control<'_>,
    names: &mut HashSet<String>,
) -> Result<()> {
    control.check()?;
    safe_relative(name)?;
    let metadata = fs::symlink_metadata(source)?;
    if metadata.file_type().is_symlink() {
        return Err(Error::Invalid("Symbolic links are not supported".into()));
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Err(Error::Invalid("Reparse points are not supported".into()));
        }
    }
    if names.len() >= MAX_ENTRIES || !names.insert(name.to_lowercase()) {
        return Err(Error::Invalid(
            "Too many entries or duplicate archive paths".into(),
        ));
    }
    let level = if settings.adaptive
        && metadata.is_file()
        && crate::sampling::incompressible(source, control)?
    {
        0
    } else {
        settings.level
    };
    // Level zero selects ZIP Store; levels 1..=9 select Deflate.
    let method = if level == 0 {
        zip::CompressionMethod::Stored
    } else {
        zip::CompressionMethod::Deflated
    };
    let mut options = FileOptions::<()>::default()
        .compression_method(method)
        .compression_level(if level == 0 { None } else { Some(level) })
        .large_file(true);
    if let Some(password) = password {
        options = options.with_aes_encryption(zip::AesMode::Aes256, password);
    }
    if metadata.is_dir() {
        writer.add_directory(format!("{name}/"), options)?;
        for item in fs::read_dir(source)? {
            let item = item?;
            let child = item
                .file_name()
                .into_string()
                .map_err(|_| Error::Invalid("Non-Unicode filename".into()))?;
            add(
                writer,
                &item.path(),
                &format!("{name}/{child}"),
                settings,
                password,
                control,
                names,
            )?;
        }
    } else if metadata.is_file() {
        writer.start_file(name, options)?;
        control.copy(
            &mut BufReader::new(File::open(source)?),
            writer,
            name,
            u64::MAX,
        )?;
    } else {
        return Err(Error::Invalid(
            "Special filesystem entries are not supported".into(),
        ));
    }
    Ok(())
}

pub fn create(
    sources: &[std::path::PathBuf],
    output: &Path,
    level: i64,
    control: &mut Control<'_>,
) -> Result<()> {
    create_configured(
        sources,
        output,
        &CompressionOptions::for_level(level),
        None,
        control,
    )
}
pub fn create_configured(
    sources: &[std::path::PathBuf],
    output: &Path,
    settings: &CompressionOptions,
    password: Option<&str>,
    control: &mut Control<'_>,
) -> Result<()> {
    let level = settings.level;
    if !(0..=9).contains(&level)
        || !output
            .extension()
            .and_then(|v| v.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("zip"))
    {
        return Err(Error::Invalid(
            "Select sources, a .zip destination, and a level from 0 (Store) to 9".into(),
        ));
    }
    let parent = output
        .parent()
        .ok_or_else(|| Error::Invalid("Destination needs a parent directory".into()))?
        .canonicalize()?;
    if output.exists() {
        return Err(Error::Invalid(
            "Destination already exists; choose a new name".into(),
        ));
    }
    for source in sources {
        if source.is_dir() && parent.starts_with(source.canonicalize()?) {
            return Err(Error::Invalid(
                "Archive destination must be outside the selected source folders".into(),
            ));
        }
    }
    let mut temporary = tempfile::NamedTempFile::new_in(&parent)?;
    {
        let mut writer = ZipWriter::new(BufWriter::new(temporary.as_file_mut()));
        let mut names = HashSet::new();
        for source in sources {
            let name = source
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| Error::Invalid("Invalid source name".into()))?;
            add(
                &mut writer,
                source,
                name,
                settings,
                password,
                control,
                &mut names,
            )?;
        }
        writer.finish()?.flush()?;
    }
    temporary.as_file().sync_all()?;
    test_with_password(temporary.path(), password, control)?;
    control.check()?;
    temporary
        .persist_noclobber(output)
        .map_err(|error| Error::Io(error.error))?;
    Ok(())
}

/// Extraction only publishes to a new folder. Existing output is never merged or overwritten.
pub fn extract(source: &Path, destination: &Path, control: &mut Control<'_>) -> Result<()> {
    extract_with_password(source, destination, None, control)
}
pub fn extract_with_password(
    source: &Path,
    destination: &Path,
    password: Option<&str>,
    control: &mut Control<'_>,
) -> Result<()> {
    if destination.exists() {
        return Err(Error::Invalid(
            "Extraction requires a new destination folder".into(),
        ));
    }
    let parent = destination
        .parent()
        .ok_or_else(|| Error::Invalid("Destination needs a parent".into()))?
        .canonicalize()?;
    let temporary = tempfile::tempdir_in(&parent)?;
    let mut archive = open(source)?;
    let mut names = HashSet::new();
    let mut ancestors = HashMap::new();
    let mut remaining = MAX_OUTPUT;
    for index in 0..archive.len() {
        control.check()?;
        let mut file = decrypted(&mut archive, index, password)?;
        let name = file.name()?.into_owned();
        let relative = safe_relative(&name)?;
        // Track implicit parent directories too: A/file and a/other collide on Windows.
        let mut prefix = std::path::PathBuf::new();
        for component in relative.components() {
            prefix.push(component);
            let spelling = prefix.to_string_lossy().into_owned();
            if let Some(previous) = ancestors.insert(spelling.to_lowercase(), spelling.clone())
                && previous != spelling
            {
                return Err(Error::Invalid(format!(
                    "Case-insensitive path collision: {name}"
                )));
            }
        }
        let mode = file.unix_mode().unwrap_or(0) & 0o170000;
        if !matches!(mode, 0 | 0o100000 | 0o040000) {
            return Err(Error::Invalid(format!(
                "Unsupported special archive entry: {name}"
            )));
        }
        if relative.components().count() > 64
            || !names.insert(relative.to_string_lossy().to_lowercase())
            || file.is_symlink()
        {
            return Err(Error::Invalid(format!(
                "Duplicate path, link, or excessive depth: {name}"
            )));
        }
        if file.size() > remaining
            || (file.size() > 1024 * 1024 && file.size() / file.compressed_size().max(1) > 1000)
        {
            return Err(Error::Invalid(
                "Archive exceeds extraction safety limits".into(),
            ));
        }
        let output = temporary.path().join(relative);
        if file.is_dir() {
            fs::create_dir_all(output)?;
        } else {
            if let Some(parent) = output.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut writer =
                BufWriter::new(File::options().write(true).create_new(true).open(output)?);
            let bytes = control.copy(&mut file, &mut writer, &name, remaining)?;
            remaining -= bytes;
            writer.flush()?;
            writer.get_ref().sync_all()?;
        }
    }
    control.check()?;
    if destination.exists() {
        return Err(Error::Invalid(
            "Destination appeared during extraction".into(),
        ));
    }
    fs::rename(temporary.path(), destination)?;
    Ok(())
}

fn decrypted<'a>(
    archive: &'a mut ZipArchive<BufReader<File>>,
    index: usize,
    password: Option<&str>,
) -> Result<zip::read::ZipFile<'a, BufReader<File>>> {
    if password.is_none() && archive.by_index_raw(index)?.encrypted() {
        return Err(Error::PasswordRequired);
    }
    let result = match password {
        Some(value) => archive.by_index_decrypt(index, value.as_bytes()),
        None => archive.by_index(index),
    };
    result.map_err(|error| match error {
        zip::result::ZipError::InvalidPassword => Error::InvalidPassword,
        other => Error::Zip(other),
    })
}
