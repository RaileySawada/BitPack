use crate::{Entry, Error, Result, jobs::Control, security::safe_relative};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{self, BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
};

pub const MAX_ENTRIES: usize = 100_000;
pub const MAX_OUTPUT: u64 = 20 * 1024 * 1024 * 1024;

#[derive(Default)]
pub struct Paths {
    names: HashSet<String>,
    ancestors: HashMap<String, String>,
}
impl Paths {
    pub fn check(&mut self, name: &str) -> Result<PathBuf> {
        let relative = safe_relative(name)?;
        if self.names.len() >= MAX_ENTRIES
            || !self.names.insert(relative.to_string_lossy().to_lowercase())
        {
            return Err(Error::Invalid(
                "Too many entries or duplicate archive paths.".into(),
            ));
        }
        let mut prefix = PathBuf::new();
        for component in relative.components() {
            prefix.push(component);
            let spelling = prefix.to_string_lossy().into_owned();
            if let Some(previous) = self
                .ancestors
                .insert(spelling.to_lowercase(), spelling.clone())
                && previous != spelling
            {
                return Err(Error::Invalid(format!(
                    "Case-insensitive path collision: {name}"
                )));
            }
        }
        Ok(relative)
    }
}

pub struct Sink<'a, 'b> {
    root: Option<&'a Path>,
    paths: Paths,
    remaining: u64,
    pub entries: Vec<Entry>,
    pub control: &'a mut Control<'b>,
}
impl<'a, 'b> Sink<'a, 'b> {
    pub fn new(root: Option<&'a Path>, control: &'a mut Control<'b>) -> Self {
        Self {
            root,
            paths: Paths::default(),
            remaining: MAX_OUTPUT,
            entries: Vec::new(),
            control,
        }
    }
    pub fn entry(
        &mut self,
        name: &str,
        directory: bool,
        size: Option<u64>,
        reader: &mut dyn Read,
    ) -> Result<()> {
        self.control.check()?;
        let relative = self.paths.check(name)?;
        if directory && size.is_some_and(|size| size != 0) {
            return Err(Error::Invalid(
                "Directory entries cannot contain file data.".into(),
            ));
        }
        if size.is_some_and(|size| size > self.remaining) {
            return Err(Error::Invalid(
                "Archive exceeds the 20 GiB output limit.".into(),
            ));
        }
        let mut bytes = 0;
        if let Some(root) = self.root {
            let target = root.join(&relative);
            if directory {
                fs::create_dir_all(target)?;
            } else {
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut writer =
                    BufWriter::new(File::options().create_new(true).write(true).open(target)?);
                bytes = self.control.copy(
                    reader,
                    &mut writer,
                    name,
                    size.unwrap_or(self.remaining).min(self.remaining),
                )?;
                writer.flush()?;
                writer.get_ref().sync_all()?;
            }
        } else if !directory {
            bytes = self.control.copy(
                reader,
                &mut io::sink(),
                name,
                size.unwrap_or(self.remaining).min(self.remaining),
            )?;
        }
        if !directory && size.is_some_and(|size| size != bytes) {
            return Err(Error::Invalid(format!("Entry size mismatch: {name}")));
        }
        self.remaining -= bytes;
        self.entries.push(Entry {
            name: name.replace('\\', "/"),
            path: self.entries.len().to_string(),
            is_dir: directory,
            size: bytes,
            packed_size: None,
            modified: None,
        });
        Ok(())
    }
}

pub fn sources(
    paths: &[PathBuf],
    parent: &Path,
    control: &Control<'_>,
) -> Result<Vec<(PathBuf, Entry)>> {
    let mut entries = Vec::new();
    let mut names = Paths::default();
    for path in paths {
        if path.is_dir() && parent.starts_with(path.canonicalize()?) {
            return Err(Error::Invalid(
                "Archive destination must be outside the source folders.".into(),
            ));
        }
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| Error::Invalid("Invalid source name.".into()))?;
        collect(path, name, &mut entries, &mut names, control)?;
    }
    Ok(entries)
}
fn collect(
    path: &Path,
    name: &str,
    entries: &mut Vec<(PathBuf, Entry)>,
    names: &mut Paths,
    control: &Control<'_>,
) -> Result<()> {
    control.check()?;
    names.check(name)?;
    let metadata = fs::symlink_metadata(path)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Err(Error::Invalid("Reparse points are not supported.".into()));
        }
    }
    if metadata.is_symlink() || !(metadata.is_dir() || metadata.is_file()) {
        return Err(Error::Invalid(
            "Links and special files are not supported.".into(),
        ));
    }
    entries.push((
        path.into(),
        Entry {
            name: name.into(),
            path: entries.len().to_string(),
            is_dir: metadata.is_dir(),
            size: if metadata.is_dir() { 0 } else { metadata.len() },
            packed_size: None,
            modified: None,
        },
    ));
    if metadata.is_dir() {
        for child in fs::read_dir(path)? {
            let child = child?;
            let child_name = child
                .file_name()
                .into_string()
                .map_err(|_| Error::Invalid("Non-Unicode filename.".into()))?;
            collect(
                &child.path(),
                &format!("{name}/{child_name}"),
                entries,
                names,
                control,
            )?;
        }
    }
    Ok(())
}

pub struct SourceReader<'a, 'b> {
    pub reader: BufReader<File>,
    pub control: &'a mut Control<'b>,
    pub name: &'a str,
}
impl Read for SourceReader<'_, '_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.control.check().map_err(io::Error::other)?;
        let read = self.reader.read(buffer)?;
        self.control.advance(read as u64, self.name);
        Ok(read)
    }
}
