mod common;
mod seven_zip;
mod tar_stream;

use crate::options::{CompressionOptions, validate_password};
use crate::{Entry, Error, Result, archive, jobs::Control};
use common::Sink;
use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

#[derive(Clone, Copy)]
enum Codec {
    Gzip,
    Bzip2,
    Xz,
    Zstd,
    Lz4,
}
#[derive(Clone, Copy)]
enum Format {
    Zip,
    SevenZip,
    Tar,
    Stream(Codec),
}

fn detect(path: &Path) -> Result<Format> {
    let mut prefix = Vec::new();
    File::open(path)?.take(512).read_to_end(&mut prefix)?;
    if prefix.starts_with(b"PK\x03\x04") || prefix.starts_with(b"PK\x05\x06") {
        return Ok(Format::Zip);
    }
    if prefix.starts_with(b"7z\xbc\xaf\x27\x1c") {
        return Ok(Format::SevenZip);
    }
    if prefix.starts_with(&[0x1f, 0x8b]) {
        return Ok(Format::Stream(Codec::Gzip));
    }
    if prefix.starts_with(b"BZh") {
        return Ok(Format::Stream(Codec::Bzip2));
    }
    if prefix.starts_with(&[0xfd, 0x37, 0x7a, 0x58, 0x5a, 0x00]) {
        return Ok(Format::Stream(Codec::Xz));
    }
    if prefix.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]) {
        return Ok(Format::Stream(Codec::Zstd));
    }
    if prefix.starts_with(&[0x04, 0x22, 0x4d, 0x18]) {
        return Ok(Format::Stream(Codec::Lz4));
    }
    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("tar"))
        || prefix.len() == 512
            && (&prefix[257..262] == b"ustar" || prefix.iter().all(|byte| *byte == 0))
    {
        return Ok(Format::Tar);
    }
    Err(Error::Invalid(
        "Unsupported or damaged archive. Supported: ZIP, 7z, TAR, gzip, bzip2, XZ, Zstandard, and LZ4.".into(),
    ))
}
fn output_format(path: &Path) -> Result<Format> {
    let name = path.to_string_lossy().to_lowercase();
    if name.ends_with(".zip") {
        Ok(Format::Zip)
    } else if name.ends_with(".7z") {
        Ok(Format::SevenZip)
    } else if name.ends_with(".tar.zst") || name.ends_with(".tzst") {
        Ok(Format::Stream(Codec::Zstd))
    } else if name.ends_with(".tar.lz4") {
        Ok(Format::Stream(Codec::Lz4))
    } else if name.ends_with(".tar") {
        Ok(Format::Tar)
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        Ok(Format::Stream(Codec::Gzip))
    } else if name.ends_with(".tar.bz2") || name.ends_with(".tbz2") {
        Ok(Format::Stream(Codec::Bzip2))
    } else if name.ends_with(".tar.xz") || name.ends_with(".txz") {
        Ok(Format::Stream(Codec::Xz))
    } else {
        Err(Error::Invalid(
            "Choose a .zip, .7z, .tar, .tar.gz, .tar.bz2, .tar.xz, .tar.zst, or .tar.lz4 destination.".into(),
        ))
    }
}
fn scan(
    path: &Path,
    format: Format,
    password: Option<&str>,
    sink: &mut Sink<'_, '_>,
) -> Result<()> {
    if matches!(format, Format::SevenZip) {
        seven_zip::scan(path, password, sink)
    } else {
        tar_stream::scan(path, format, sink)
    }
}
pub fn list(path: &Path) -> Result<Vec<Entry>> {
    list_with_password(path, None)
}
pub fn list_with_password(path: &Path, password: Option<&str>) -> Result<Vec<Entry>> {
    validate_password(password)?;
    let format = detect(path)?;
    match format {
        Format::Zip => archive::list(path),
        Format::SevenZip => seven_zip::list(path, password),
        _ => {
            let cancelled = AtomicBool::new(false);
            let mut control = Control::new(&cancelled, &|_| {});
            let mut sink = Sink::new(None, &mut control);
            scan(path, format, password, &mut sink)?;
            Ok(sink.entries)
        }
    }
}
pub fn test(path: &Path, control: &mut Control<'_>) -> Result<()> {
    test_with_password(path, None, control)
}
pub fn test_with_password(
    path: &Path,
    password: Option<&str>,
    control: &mut Control<'_>,
) -> Result<()> {
    validate_password(password)?;
    control.check()?;
    let format = detect(path)?;
    if matches!(format, Format::Zip) {
        return archive::test_with_password(path, password, control);
    }
    scan(path, format, password, &mut Sink::new(None, control))
}
pub fn create(
    sources: &[PathBuf],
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
    sources: &[PathBuf],
    output: &Path,
    options: &CompressionOptions,
    password: Option<&str>,
    control: &mut Control<'_>,
) -> Result<()> {
    validate_password(password)?;
    let options = options.validate(output, password.is_some())?;
    let level = options.level;
    if !(0..=9).contains(&level) {
        return Err(Error::Invalid(
            "Select sources and a compression level from 0 to 9.".into(),
        ));
    }
    let format = output_format(output)?;
    if matches!(format, Format::Zip) {
        return archive::create_configured(sources, output, &options, password, control);
    }
    if fs::symlink_metadata(output).is_ok() {
        return Err(Error::Invalid(
            "Destination already exists; choose a new name.".into(),
        ));
    }
    let parent = output
        .parent()
        .ok_or_else(|| Error::Invalid("Destination needs a parent folder.".into()))?
        .canonicalize()?;
    let entries = common::sources(sources, &parent, control)?;
    let mut temporary = tempfile::NamedTempFile::new_in(&parent)?;
    match format {
        Format::SevenZip => seven_zip::create(
            temporary.as_file_mut(),
            &entries,
            &options,
            password,
            control,
        )?,
        Format::Tar => {
            tar_stream::create(temporary.as_file_mut(), None, &entries, &options, control)?
        }
        Format::Stream(codec) => tar_stream::create(
            temporary.as_file_mut(),
            Some(codec),
            &entries,
            &options,
            control,
        )?,
        Format::Zip => unreachable!(),
    }
    temporary.as_file().sync_all()?;
    test_with_password(temporary.path(), password, control)?;
    control.check()?;
    temporary
        .persist_noclobber(output)
        .map_err(|error| Error::Io(error.error))?;
    Ok(())
}

pub fn extract(source: &Path, destination: &Path, control: &mut Control<'_>) -> Result<()> {
    extract_with_password(source, destination, None, control)
}
pub fn extract_with_password(
    source: &Path,
    destination: &Path,
    password: Option<&str>,
    control: &mut Control<'_>,
) -> Result<()> {
    validate_password(password)?;
    if fs::symlink_metadata(destination).is_ok() {
        return Err(Error::Invalid(
            "Extraction requires a new destination folder.".into(),
        ));
    }
    let parent = destination
        .parent()
        .ok_or_else(|| Error::Invalid("Destination needs a parent folder.".into()))?
        .canonicalize()?;
    let holder = tempfile::tempdir_in(&parent)?;
    let stage = holder.path().join("contents");
    unpack(source, &stage, password, control)?;
    publish(&stage, destination, true, control)
}
pub fn extract_here(source: &Path, destination: &Path, control: &mut Control<'_>) -> Result<()> {
    extract_here_with_password(source, destination, None, control)
}
pub fn extract_here_with_password(
    source: &Path,
    destination: &Path,
    password: Option<&str>,
    control: &mut Control<'_>,
) -> Result<()> {
    validate_password(password)?;
    let destination = destination.canonicalize()?;
    if !destination.is_dir() {
        return Err(Error::Invalid("Extract Here requires a folder.".into()));
    }
    let holder = tempfile::tempdir_in(&destination)?;
    let stage = holder.path().join("contents");
    unpack(source, &stage, password, control)?;
    publish(&stage, &destination, false, control)
}
fn unpack(
    source: &Path,
    stage: &Path,
    password: Option<&str>,
    control: &mut Control<'_>,
) -> Result<()> {
    let format = detect(source)?;
    if matches!(format, Format::Zip) {
        return archive::extract_with_password(source, stage, password, control);
    }
    fs::create_dir(stage)?;
    scan(
        source,
        format,
        password,
        &mut Sink::new(Some(stage), control),
    )
}

/// Claim output names atomically and roll back only paths this operation created.
fn publish(
    stage: &Path,
    destination: &Path,
    new_folder: bool,
    control: &mut Control<'_>,
) -> Result<()> {
    let mut created: Vec<(PathBuf, bool)> = Vec::new();
    let result = (|| {
        if new_folder {
            fs::create_dir(destination)?;
            created.push((destination.into(), true));
        }
        let entries = fs::read_dir(stage)?.collect::<io::Result<Vec<_>>>()?;
        for entry in &entries {
            if fs::symlink_metadata(destination.join(entry.file_name())).is_ok() {
                return Err(Error::Invalid(format!(
                    "{} already exists. Choose Extract To with a new folder; nothing was overwritten.",
                    entry.file_name().to_string_lossy()
                )));
            }
        }
        for entry in entries {
            publish_entry(
                &entry.path(),
                &destination.join(entry.file_name()),
                &mut created,
                control,
            )?;
        }
        control.check()
    })();
    if let Err(error) = result {
        let mut leftover = Vec::new();
        for (path, directory) in created.into_iter().rev() {
            let removed = if directory {
                fs::remove_dir(&path)
            } else {
                fs::remove_file(&path)
            };
            if removed.is_err() && path.exists() {
                leftover.push(path.display().to_string());
            }
        }
        if !leftover.is_empty() {
            return Err(Error::Invalid(format!(
                "{error}. Partial outputs remain: {}",
                leftover.join(", ")
            )));
        }
        return Err(error);
    }
    Ok(())
}
fn publish_entry(
    source: &Path,
    target: &Path,
    created: &mut Vec<(PathBuf, bool)>,
    control: &mut Control<'_>,
) -> Result<()> {
    control.check()?;
    if source.is_dir() {
        fs::create_dir(target)?;
        created.push((target.into(), true));
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            publish_entry(
                &entry.path(),
                &target.join(entry.file_name()),
                created,
                control,
            )?;
        }
    } else if fs::hard_link(source, target).is_ok() {
        created.push((target.into(), false));
    } else {
        let mut output = File::options().create_new(true).write(true).open(target)?;
        created.push((target.into(), false));
        control.copy(
            &mut File::open(source)?,
            &mut output,
            &target.to_string_lossy(),
            common::MAX_OUTPUT,
        )?;
        output.sync_all()?;
    }
    Ok(())
}
