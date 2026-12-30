use super::common::{MAX_ENTRIES, MAX_OUTPUT, Paths, Sink};
use crate::{Entry, Error, Result, jobs::Control};
use sevenz_rust2::{
    ArchiveEntry, ArchiveReader, ArchiveWriter, EntryDecision, Password,
    encoder_options::{AesEncoderOptions, Lzma2Options},
};
use std::{
    cell::RefCell,
    fs::File,
    io::{self, BufReader, Read},
    path::{Path, PathBuf},
};

fn error(error: sevenz_rust2::Error) -> Error {
    match error {
        sevenz_rust2::Error::PasswordRequired => Error::PasswordRequired,
        sevenz_rust2::Error::MaybeBadPassword(_) => Error::InvalidPassword,
        other => Error::Invalid(format!("7z: {other}")),
    }
}
fn reader(path: &Path, password: Option<&str>) -> Result<ArchiveReader<BufReader<File>>> {
    let mut reader = ArchiveReader::new_with_memory_limit(
        BufReader::new(File::open(path)?),
        password.map(Password::new).unwrap_or_default(),
        256 * 1024,
    )
    .map_err(error)?;
    reader.set_thread_count(1);
    if reader.archive().files.len() > MAX_ENTRIES {
        return Err(Error::Invalid("Archive entry limit exceeded.".into()));
    }
    Ok(reader)
}
fn check_entry(entry: &ArchiveEntry) -> Result<()> {
    let mode = (entry.windows_attributes >> 16) & 0o170000;
    if entry.is_anti_item
        || entry.windows_attributes & 0x400 != 0
        || !matches!(mode, 0 | 0o100000 | 0o040000)
    {
        return Err(Error::Invalid(format!(
            "Unsupported link or special 7z entry: {}",
            entry.name
        )));
    }
    Ok(())
}
pub fn list(path: &Path, password: Option<&str>) -> Result<Vec<Entry>> {
    let reader = reader(path, password)?;
    let mut names = Paths::default();
    let mut remaining = MAX_OUTPUT;
    reader
        .archive()
        .files
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            check_entry(entry)?;
            names.check(&entry.name)?;
            remaining = remaining
                .checked_sub(entry.size)
                .ok_or_else(|| Error::Invalid("Archive exceeds the output limit.".into()))?;
            Ok(Entry {
                name: entry.name.replace('\\', "/"),
                path: index.to_string(),
                is_dir: entry.is_directory,
                size: entry.size,
                packed_size: None,
                modified: None,
            })
        })
        .collect()
}
pub fn scan(path: &Path, password: Option<&str>, sink: &mut Sink<'_, '_>) -> Result<()> {
    let mut reader = reader(path, password)?;
    let encrypted =
        (0..reader.archive().files.len()).any(|index| reader.archive().is_file_encrypted(index));
    let mut failure = None;
    let result = reader.for_each_entries_with_decision_allowing_surplus(|entry, input| {
        let result = check_entry(entry).and_then(|_| {
            let mut decoded = DecoderErrors {
                input,
                invalid: false,
            };
            let result = sink.entry(
                &entry.name,
                entry.is_directory,
                Some(entry.size),
                &mut decoded,
            );
            // A wrong 7z password can surface as a codec read error. Keep
            // destination, path-validation and cancellation failures intact.
            if encrypted && decoded.invalid {
                Err(Error::InvalidPassword)
            } else {
                result
            }
        });
        if let Err(error) = result {
            let message = error.to_string();
            failure = Some(error);
            return Err(io::Error::other(message).into());
        }
        Ok(EntryDecision::Continue)
    });
    if let Some(error) = failure {
        return Err(error);
    }
    result.map_err(|failure| match failure {
        sevenz_rust2::Error::ChecksumVerificationFailed if encrypted => Error::InvalidPassword,
        other => error(other),
    })
}

struct DecoderErrors<'a> {
    input: &'a mut dyn Read,
    invalid: bool,
}
impl Read for DecoderErrors<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let result = self.input.read(buffer);
        if let Err(error) = &result {
            self.invalid = matches!(
                error.kind(),
                io::ErrorKind::InvalidInput
                    | io::ErrorKind::InvalidData
                    | io::ErrorKind::UnexpectedEof
            );
        }
        result
    }
}

// Solid readers share progress on the calling thread. File handles open lazily
// and close at EOF, so a block never opens every source file at once.
struct SolidReader<'a, 'b, 'c> {
    path: &'a Path,
    name: &'a str,
    file: Option<BufReader<File>>,
    finished: bool,
    control: &'a RefCell<&'b mut Control<'c>>,
}
impl Read for SolidReader<'_, '_, '_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.control.borrow().check().map_err(io::Error::other)?;
        if self.finished || buffer.is_empty() {
            return Ok(0);
        }
        if self.file.is_none() {
            self.file = Some(BufReader::new(File::open(self.path)?));
        }
        let count = self.file.as_mut().expect("source is open").read(buffer)?;
        self.control.borrow_mut().advance(count as u64, self.name);
        if count == 0 {
            self.file = None;
            self.finished = true;
        }
        Ok(count)
    }
}
pub fn create(
    file: &mut File,
    entries: &[(PathBuf, Entry)],
    options: &crate::options::CompressionOptions,
    password: Option<&str>,
    control: &mut Control<'_>,
) -> Result<()> {
    let mut writer = ArchiveWriter::new(file).map_err(error)?;
    let dictionary = options.dictionary_size.unwrap_or(8 * 1024 * 1024);
    let mut lzma = if options.threads > 1 {
        Lzma2Options::from_level_mt(options.level as u32, options.threads as u32, dictionary * 2)
    } else {
        Lzma2Options::from_level(options.level as u32)
    };
    lzma.set_dictionary_size(dictionary as u32);
    let mut methods = vec![lzma.into()];
    if let Some(password) = password {
        methods.insert(0, AesEncoderOptions::new(Password::new(password)).into());
    }
    writer.set_content_methods(methods);
    writer.set_encrypt_header(options.encrypt_headers);
    let progress = RefCell::new(control);
    let mut files = Vec::new();
    for (path, entry) in entries {
        progress.borrow().check()?;
        if entry.is_dir {
            writer
                .push_archive_entry(ArchiveEntry::new_directory(&entry.name), None::<io::Empty>)
                .map_err(error)?;
        } else {
            files.push((path, entry));
        }
    }
    if options.solid_block_size.is_some() {
        files.sort_by_key(|(path, _)| path.extension().map(|value| value.to_ascii_lowercase()));
    }
    let mut start = 0;
    while start < files.len() {
        let mut end = start + 1;
        let mut size = files[start].1.size;
        if let Some(limit) = options.solid_block_size {
            while end < files.len()
                && end - start < 256
                && size.saturating_add(files[end].1.size) <= limit
            {
                size += files[end].1.size;
                end += 1;
            }
        }
        let names = files[start..end]
            .iter()
            .map(|(_, entry)| ArchiveEntry::new_file(&entry.name))
            .collect();
        let readers = files[start..end]
            .iter()
            .map(|(path, entry)| {
                sevenz_rust2::SourceReader::new(SolidReader {
                    path,
                    name: &entry.name,
                    file: None,
                    finished: false,
                    control: &progress,
                })
            })
            .collect();
        writer.push_archive_entries(names, readers).map_err(error)?;
        start = end;
    }
    writer.finish()?;
    Ok(())
}
