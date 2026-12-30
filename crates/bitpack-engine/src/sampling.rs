//! Bounded in-memory estimates. Samples are never written to a separate file.
use crate::{Result, jobs::Control};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
};

pub fn incompressible(path: &Path, control: &Control<'_>) -> Result<bool> {
    let mut file = File::open(path)?;
    let length = file.metadata()?.len();
    if length < 4096 {
        return Ok(false);
    }
    let mut sample = Vec::with_capacity(3 * 65536);
    let mut offsets = vec![0, length / 2, length.saturating_sub(65536)];
    offsets.sort_unstable();
    offsets.dedup();
    for offset in offsets {
        control.check()?;
        file.seek(SeekFrom::Start(offset))?;
        Read::by_ref(&mut file)
            .take(65536)
            .read_to_end(&mut sample)?;
    }
    let mut encoder = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(&sample)?;
    let compressed = encoder.finish()?;
    Ok(compressed.len() as u64 * 100 >= sample.len() as u64 * 98)
}
