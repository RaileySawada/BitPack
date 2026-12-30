//! Typed, validated settings shared by the GUI and the standalone CLI.
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const MIB: u64 = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CompressionAlgorithm {
    Store,
    Deflate,
    Lzma2,
    Bzip2,
    Xz,
    Zstandard,
    Lz4,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct CompressionOptions {
    pub algorithm: Option<CompressionAlgorithm>,
    pub level: i64,
    pub threads: usize,
    pub memory_limit: u64,
    pub dictionary_size: Option<u64>,
    pub solid_block_size: Option<u64>,
    pub encrypt_headers: bool,
    pub adaptive: bool,
}
impl Default for CompressionOptions {
    fn default() -> Self {
        Self {
            algorithm: None,
            level: 6,
            threads: 1,
            memory_limit: if cfg!(target_os = "android") {
                128 * MIB
            } else {
                512 * MIB
            },
            dictionary_size: None,
            solid_block_size: None,
            encrypt_headers: false,
            adaptive: false,
        }
    }
}
impl CompressionOptions {
    pub fn for_level(level: i64) -> Self {
        Self {
            level,
            ..Self::default()
        }
    }
    pub fn validate(&self, output: &Path, encrypted: bool) -> Result<Self> {
        let name = output.to_string_lossy().to_ascii_lowercase();
        let zip = name.ends_with(".zip");
        let seven = name.ends_with(".7z");
        let xz = name.ends_with(".tar.xz") || name.ends_with(".txz");
        let tar = name.ends_with(".tar");
        let zstd = name.ends_with(".tar.zst") || name.ends_with(".tzst");
        let lz4 = name.ends_with(".tar.lz4");
        let bzip = name.ends_with(".tar.bz2") || name.ends_with(".tbz2");
        let gzip = name.ends_with(".tar.gz") || name.ends_with(".tgz");
        if !(zip || seven || tar || xz || bzip || gzip || zstd || lz4)
            || !(0..=9).contains(&self.level)
            || !(32 * MIB..=4096 * MIB).contains(&self.memory_limit)
            || self.threads == 0
            || self.threads > 64
        {
            return Err(Error::Invalid(
                "Choose a supported output, level 0-9, 1-64 workers and 32-4096 MiB memory budget."
                    .into(),
            ));
        }
        let expected = if tar || zip && self.level == 0 {
            CompressionAlgorithm::Store
        } else if seven {
            CompressionAlgorithm::Lzma2
        } else if xz {
            CompressionAlgorithm::Xz
        } else if zstd {
            CompressionAlgorithm::Zstandard
        } else if lz4 {
            CompressionAlgorithm::Lz4
        } else if bzip {
            CompressionAlgorithm::Bzip2
        } else {
            CompressionAlgorithm::Deflate
        };
        if self
            .algorithm
            .is_some_and(|algorithm| algorithm != expected)
        {
            return Err(Error::Invalid(
                "Compression algorithm is incompatible with the archive format/level.".into(),
            ));
        }
        if encrypted && !(zip || seven) || self.encrypt_headers && (!seven || !encrypted) {
            return Err(Error::Invalid("AES encryption requires ZIP or 7z; filename encryption requires a password and 7z.".into()));
        }
        if self.solid_block_size.is_some() && !seven
            || self.dictionary_size.is_some() && !(seven || xz)
            || self.adaptive && !zip
            || self.threads != 1 && !seven
        {
            return Err(Error::Invalid("Solid blocks and parallel compression require 7z; dictionaries require 7z/XZ; sampling requires ZIP.".into()));
        }
        if self
            .solid_block_size
            .is_some_and(|size| !(MIB..=4096 * MIB).contains(&size))
        {
            return Err(Error::Invalid(
                "Solid block size must be 1-4096 MiB.".into(),
            ));
        }
        if lz4 && self.level != 1 {
            return Err(Error::Invalid(
                "LZ4 uses a fixed fast preset; select compression level 1.".into(),
            ));
        }
        if zstd && self.memory_limit < 128 * MIB {
            return Err(Error::Invalid(
                "Zstandard levels 0-9 require at least a 128 MiB budget.".into(),
            ));
        }
        let mut result = self.clone();
        result.algorithm = Some(expected);
        if seven || xz {
            let mut codec = lzma_rust2::LzmaOptions::with_preset(self.level as u32);
            if let Some(size) = self.dictionary_size {
                if !(65536..=64 * MIB).contains(&size) || !size.is_power_of_two() {
                    return Err(Error::Invalid(
                        "Dictionary must be a power of two between 64 KiB and 64 MiB.".into(),
                    ));
                }
                codec.dict_size = size as u32;
            }
            // Includes codec estimate, input/output chunks and bookkeeping reserve.
            let estimate = |codec: &lzma_rust2::LzmaOptions| {
                u64::from(codec.get_memory_usage()) * 1024
                    + u64::from(codec.dict_size) * 8
                    + 32 * MIB
            };
            while estimate(&codec) > self.memory_limit
                && self.dictionary_size.is_none()
                && codec.dict_size > 65536
            {
                codec.dict_size /= 2;
            }
            let per_worker = estimate(&codec);
            if per_worker > self.memory_limit {
                return Err(Error::Invalid("Memory budget is too small for the selected dictionary. Reduce dictionary size or raise the budget.".into()));
            }
            let cpu = std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1);
            result.threads = self
                .threads
                .min(cpu)
                .min((self.memory_limit / per_worker) as usize)
                .max(1);
            result.dictionary_size = Some(u64::from(codec.dict_size));
        }
        Ok(result)
    }
}

pub fn validate_password(password: Option<&str>) -> Result<()> {
    if password.is_some_and(|value| value.is_empty() || value.len() > 1024 || value.contains('\0'))
    {
        return Err(Error::Invalid(
            "Password must contain 1-1024 UTF-8 bytes without NUL characters.".into(),
        ));
    }
    Ok(())
}
