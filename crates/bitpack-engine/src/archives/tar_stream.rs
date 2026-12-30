use super::{
    Codec, Format,
    common::{MAX_OUTPUT, Sink, SourceReader},
};
use crate::{Entry, Error, Result, jobs::Control};
use std::{
    fs::File,
    io::{self, BufReader, BufWriter, Cursor, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

struct BoundedReader<'a> {
    inner: Box<dyn Read>,
    remaining: u64,
    cancelled: &'a AtomicBool,
}
impl Read for BoundedReader<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(io::Error::other("Operation cancelled"));
        }
        let count = buffer
            .len()
            .min(self.remaining.saturating_add(1).min(usize::MAX as u64) as usize);
        let read = self.inner.read(&mut buffer[..count])?;
        if read as u64 > self.remaining {
            return Err(io::Error::other(
                "Decompressed archive exceeds safety limits",
            ));
        }
        self.remaining -= read as u64;
        Ok(read)
    }
}

pub fn scan(path: &Path, format: Format, sink: &mut Sink<'_, '_>) -> Result<()> {
    let source = BufReader::new(File::open(path)?);
    let decoded: Box<dyn Read> = match format {
        Format::Stream(Codec::Gzip) => Box::new(flate2::read::MultiGzDecoder::new(source)),
        Format::Stream(Codec::Bzip2) => Box::new(bzip2::read::MultiBzDecoder::new(source)),
        Format::Stream(Codec::Xz) => Box::new(lzma_rust2::XzReader::new_mem_limit(
            source,
            true,
            256 * 1024,
        )),
        Format::Stream(Codec::Zstd) => {
            let mut reader = zstd::stream::read::Decoder::new(source)?;
            reader.window_log_max(26)?;
            Box::new(reader)
        }
        Format::Stream(Codec::Lz4) => Box::new(lz4_flex::frame::FrameDecoder::new(source)),
        _ => Box::new(source),
    };
    let mut bounded = BoundedReader {
        inner: decoded,
        remaining: MAX_OUTPUT + 128 * 1024 * 1024,
        cancelled: sink.control.cancelled,
    };
    let mut prefix = Vec::new();
    bounded.by_ref().take(512).read_to_end(&mut prefix)?;
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("contents")
        .to_lowercase();
    let tar = matches!(format, Format::Tar)
        || [
            ".tar.gz", ".tgz", ".tar.bz2", ".tbz2", ".tbz", ".tar.xz", ".txz", ".tar.zst", ".tzst",
            ".tar.lz4",
        ]
        .iter()
        .any(|suffix| filename.ends_with(suffix))
        || (prefix.len() == 512
            && (&prefix[257..262] == b"ustar" || prefix.iter().all(|byte| *byte == 0)));
    let mut input = Cursor::new(prefix).chain(bounded);
    if tar {
        let mut archive = tar::Archive::new(input);
        for entry in archive.entries()? {
            let mut entry = entry?;
            let kind = entry.header().entry_type();
            if !(kind.is_file() || kind.is_dir()) {
                return Err(Error::Invalid(
                    "TAR links and special files are not supported.".into(),
                ));
            }
            let name = entry
                .path()?
                .to_str()
                .ok_or_else(|| Error::Invalid("Non-Unicode archive path.".into()))?
                .to_owned();
            let size = entry.size();
            sink.entry(&name, kind.is_dir(), Some(size), &mut entry)?;
        }
        input = archive.into_inner();
        // Drain to EOF so codec checksums and concatenated stream trailers are verified.
        sink.control.copy(
            &mut input,
            &mut io::sink(),
            "Archive trailer",
            128 * 1024 * 1024,
        )?;
    } else {
        let name = path
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or("contents");
        sink.entry(name, false, None, &mut input)?;
    }
    Ok(())
}

fn write_tar<W: Write>(
    writer: W,
    entries: &[(PathBuf, Entry)],
    control: &mut Control<'_>,
) -> Result<W> {
    let mut writer = tar::Builder::new(writer);
    for (path, entry) in entries {
        control.check()?;
        // PAX path values are defined as UTF-8. Bare GNU name bytes can be
        // interpreted using the host code page by independent Windows tools.
        if !entry.name.is_ascii() {
            writer.append_pax_extensions([("path", entry.name.as_bytes())])?;
        }
        let mut header = tar::Header::new_gnu();
        header.set_mode(if entry.is_dir { 0o755 } else { 0o644 });
        header.set_size(entry.size);
        header.set_entry_type(if entry.is_dir {
            tar::EntryType::Directory
        } else {
            tar::EntryType::Regular
        });
        header.set_cksum();
        if entry.is_dir {
            writer.append_data(&mut header, &entry.name, io::empty())?;
        } else {
            writer.append_data(
                &mut header,
                &entry.name,
                SourceReader {
                    reader: BufReader::new(File::open(path)?),
                    control,
                    name: &entry.name,
                },
            )?;
        }
    }
    Ok(writer.into_inner()?)
}
pub fn create(
    file: &mut File,
    codec: Option<Codec>,
    entries: &[(PathBuf, Entry)],
    options: &crate::options::CompressionOptions,
    control: &mut Control<'_>,
) -> Result<()> {
    let level = options.level;
    let writer = BufWriter::new(file);
    let mut writer = match codec {
        None => write_tar(writer, entries, control)?,
        Some(Codec::Zstd) => write_tar(
            {
                let mut encoder = zstd::stream::write::Encoder::new(writer, level as i32)?;
                encoder.include_checksum(true)?;
                encoder
            },
            entries,
            control,
        )?
        .finish()?,
        Some(Codec::Lz4) => write_tar(
            lz4_flex::frame::FrameEncoder::with_frame_info(
                lz4_flex::frame::FrameInfo::new()
                    .content_checksum(true)
                    .block_checksums(true),
                writer,
            ),
            entries,
            control,
        )?
        .finish()
        .map_err(std::io::Error::other)?,
        Some(Codec::Gzip) => write_tar(
            flate2::write::GzEncoder::new(writer, flate2::Compression::new(level as u32)),
            entries,
            control,
        )?
        .finish()?,
        Some(Codec::Bzip2) => write_tar(
            bzip2::write::BzEncoder::new(writer, bzip2::Compression::new(level.clamp(1, 9) as u32)),
            entries,
            control,
        )?
        .finish()?,
        Some(Codec::Xz) => write_tar(
            lzma_rust2::XzWriter::new(writer, {
                let mut xz = lzma_rust2::XzOptions::with_preset(level as u32);
                if let Some(size) = options.dictionary_size {
                    xz.lzma_options.dict_size = size as u32;
                }
                xz
            })?,
            entries,
            control,
        )?
        .finish()?,
    };
    writer.flush()?;
    Ok(())
}
