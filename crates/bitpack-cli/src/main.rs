use bitpack_engine::{
    Error, archives,
    conversion::{self, ConversionRequest},
    formats,
    jobs::Control,
    options::CompressionOptions,
};
use clap::{Args, Parser, Subcommand};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use zeroize::Zeroizing;
mod benchmark;

#[derive(Parser)]
#[command(
    name = "bitpack",
    version,
    about = "BitPack native archive CLI. No graphical WebView."
)]
struct Cli {
    #[arg(long, global = true)]
    json: bool,
    #[arg(long, global = true)]
    quiet: bool,
    #[command(subcommand)]
    command: Commands,
}
#[derive(Subcommand)]
enum Commands {
    /// Create and verify a new archive. Existing destinations are refused.
    Add {
        archive: PathBuf,
        sources: Vec<PathBuf>,
        #[command(flatten)]
        compression: Compression,
        #[arg(long)]
        password_prompt: bool,
    },
    /// Extract into a new output directory, or explicitly into an existing one.
    Extract {
        archive: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        here: bool,
        #[arg(long)]
        password_prompt: bool,
    },
    Test {
        archive: PathBuf,
        #[arg(long)]
        password_prompt: bool,
    },
    List {
        archive: PathBuf,
        #[arg(long)]
        password_prompt: bool,
    },
    Info {
        archive: PathBuf,
        #[arg(long)]
        password_prompt: bool,
    },
    /// Convert through bounded private staging. Original archive is retained.
    Convert {
        archive: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[command(flatten)]
        compression: Compression,
        #[arg(long)]
        password_prompt: bool,
        #[arg(long)]
        encrypt_output: bool,
        #[arg(long)]
        allow_decrypt: bool,
        #[arg(long)]
        allow_metadata_loss: bool,
    },
    Hash {
        file: PathBuf,
        #[arg(long, default_value="sha256", value_parser=["sha256"])]
        algorithm: String,
    },
    /// Measure ZIP creation, verification and extraction, then compare SHA-256.
    Benchmark {
        directory: PathBuf,
        #[arg(long, default_value_t = 6)]
        compression_level: i64,
    },
}
#[derive(Args)]
struct Compression {
    #[arg(long, default_value_t = 6)]
    compression_level: i64,
    #[arg(long, default_value_t = 1)]
    threads: usize,
    #[arg(long, default_value="512MiB", value_parser=parse_size)]
    memory_limit: u64,
    #[arg(long, value_parser=parse_size)]
    dictionary_size: Option<u64>,
    #[arg(long, num_args=0..=1, default_missing_value="64MiB", value_parser=parse_size)]
    solid: Option<u64>,
    #[arg(long)]
    encrypt_filenames: bool,
    #[arg(long)]
    skip_incompressible: bool,
    #[arg(long, value_parser=["zip","7z","tar","tar.gz","tar.bz2","tar.xz","tar.zst","tar.lz4"])]
    format: Option<String>,
}
impl Compression {
    fn options(
        &self,
        output: &Path,
        encrypted: bool,
    ) -> bitpack_engine::Result<CompressionOptions> {
        if let Some(format) = &self.format
            && !output
                .to_string_lossy()
                .to_lowercase()
                .ends_with(&format!(".{format}"))
        {
            return Err(Error::Invalid(
                "--format must match the output extension.".into(),
            ));
        }
        CompressionOptions {
            level: self.compression_level,
            threads: self.threads,
            memory_limit: self.memory_limit,
            dictionary_size: self.dictionary_size,
            solid_block_size: self.solid,
            encrypt_headers: self.encrypt_filenames,
            adaptive: self.skip_incompressible,
            algorithm: None,
        }
        .validate(output, encrypted)
    }
}
fn parse_size(text: &str) -> Result<u64, String> {
    let text = text.trim().to_ascii_lowercase();
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    let number: u64 = text[..end]
        .parse()
        .map_err(|_| "Use a whole number and optional B/KB/MB/GB/KiB/MiB/GiB suffix.")?;
    let multiplier = match text[end..].trim() {
        "" | "b" => 1,
        "kb" => 1000,
        "mb" => 1_000_000,
        "gb" => 1_000_000_000,
        "kib" => 1024,
        "mib" => 1024 * 1024,
        "gib" => 1024 * 1024 * 1024,
        _ => return Err("Unsupported size unit.".into()),
    };
    number
        .checked_mul(multiplier)
        .filter(|value| *value > 0)
        .ok_or_else(|| "Size is zero or too large.".into())
}
fn password(prompt: bool, confirm: bool) -> bitpack_engine::Result<Option<Zeroizing<String>>> {
    if !prompt {
        return Ok(None);
    }
    let password = Zeroizing::new(rpassword::prompt_password("Archive password: ")?);
    bitpack_engine::options::validate_password(Some(&password))?;
    if confirm {
        let confirmation = Zeroizing::new(rpassword::prompt_password("Confirm password: ")?);
        if *password != *confirmation {
            return Err(Error::Invalid("Passwords do not match.".into()));
        }
    }
    Ok(Some(password))
}
fn secret(value: &Option<Zeroizing<String>>) -> Option<&str> {
    value.as_ref().map(|value| value.as_str())
}
fn hash(path: &Path, control: &mut Control<'_>) -> bitpack_engine::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 65536];
    loop {
        control.check()?;
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
        control.advance(count as u64, "SHA-256");
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}
fn run(command: &Commands, control: &mut Control<'_>) -> bitpack_engine::Result<Value> {
    match command {
        Commands::Add {
            archive,
            sources,
            compression,
            password_prompt,
        } => {
            let password = password(*password_prompt, true)?;
            let archive = absolute(archive)?;
            let options = compression.options(&archive, password.is_some())?;
            archives::create_configured(sources, &archive, &options, secret(&password), control)?;
            Ok(
                json!({"status":"created", "output":archive,"verified":true,"effectiveWorkers":options.threads,"dictionarySize":options.dictionary_size}),
            )
        }
        Commands::Extract {
            archive,
            output,
            here,
            password_prompt,
        } => {
            let password = password(*password_prompt, false)?;
            let output = absolute(output)?;
            if *here {
                archives::extract_here_with_password(archive, &output, secret(&password), control)?;
            } else {
                archives::extract_with_password(archive, &output, secret(&password), control)?;
            }
            Ok(json!({"status":"extracted","output":output}))
        }
        Commands::Test {
            archive,
            password_prompt,
        } => {
            let password = password(*password_prompt, false)?;
            archives::test_with_password(archive, secret(&password), control)?;
            Ok(json!({"status":"verified","archive":archive}))
        }
        Commands::List {
            archive,
            password_prompt,
        } => {
            let password = password(*password_prompt, false)?;
            Ok(json!({"entries":archives::list_with_password(archive, secret(&password))?}))
        }
        Commands::Info {
            archive,
            password_prompt,
        } => {
            let password = password(*password_prompt, false)?;
            let entries = archives::list_with_password(archive, secret(&password))?;
            let size = entries.iter().try_fold(0_u64, |size, entry| {
                size.checked_add(entry.size)
                    .ok_or_else(|| Error::Invalid("Archive size overflow.".into()))
            })?;
            Ok(
                json!({"archive":archive,"archiveBytes":archive.metadata()?.len(),"entries":entries.len(),"uncompressedBytes":size,"capabilities":formats::registry()}),
            )
        }
        Commands::Convert {
            archive,
            output,
            compression,
            password_prompt,
            encrypt_output,
            allow_decrypt,
            allow_metadata_loss,
        } => {
            let source_password = password(*password_prompt, false)?;
            let output_password = password(*encrypt_output, true)?;
            let output = absolute(output)?;
            let options = compression.options(&output, output_password.is_some())?;
            let report = conversion::convert(
                ConversionRequest {
                    source: archive,
                    output: &output,
                    compression: &options,
                    source_password: secret(&source_password),
                    output_password: secret(&output_password),
                    allow_decrypt: *allow_decrypt,
                    allow_metadata_loss: *allow_metadata_loss,
                },
                control,
            )?;
            Ok(json!({"status":"converted","output":output,"report":report}))
        }
        Commands::Hash { file, .. } => {
            Ok(json!({"file":file,"algorithm":"sha256","digest":hash(file, control)?}))
        }
        Commands::Benchmark {
            directory,
            compression_level,
        } => benchmark::run(directory, *compression_level, control),
    }
}
fn main() {
    let cli = Cli::parse();
    let cancelled = Arc::new(AtomicBool::new(false));
    let signal = cancelled.clone();
    if let Err(error) = ctrlc::set_handler(move || signal.store(true, Ordering::Relaxed)) {
        eprintln!("Unable to install cancellation handler: {error}");
        std::process::exit(1);
    }
    let quiet = cli.quiet || cli.json;
    let notify = |progress: bitpack_engine::jobs::Progress| {
        if !quiet {
            eprintln!("{} bytes processed", progress.processed);
        }
    };
    let result = run(&cli.command, &mut Control::new(&cancelled, &notify));
    match result {
        Ok(value) => {
            if cli.json || !cli.quiet {
                let text = if cli.json {
                    value.to_string()
                } else {
                    serde_json::to_string_pretty(&value)
                        .unwrap_or_else(|_| "Operation completed".into())
                };
                if writeln!(io::stdout().lock(), "{text}").is_err() {
                    std::process::exit(1);
                }
            }
        }
        Err(error) => {
            let code = match error {
                Error::Cancelled => 130,
                Error::PasswordRequired | Error::InvalidPassword => 3,
                _ => 1,
            };
            if cli.json {
                eprintln!(
                    "{}",
                    json!({"status":"failed","error":error.to_string(),"exitCode":code})
                );
            } else {
                eprintln!("{error}");
            }
            std::process::exit(code);
        }
    }
}

fn absolute(path: &Path) -> std::io::Result<PathBuf> {
    if path.is_absolute() {
        Ok(path.to_path_buf())
    } else {
        Ok(std::env::current_dir()?.join(path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sizes_are_checked_and_use_explicit_decimal_or_binary_units() {
        assert_eq!(parse_size("10MB").unwrap(), 10_000_000);
        assert_eq!(parse_size("10MiB").unwrap(), 10 * 1024 * 1024);
        assert!(parse_size("18446744073709551615GB").is_err());
        assert!(parse_size("0").is_err());
    }
    #[test]
    fn command_line_rejects_plaintext_password_arguments() {
        assert!(Cli::try_parse_from(["bitpack", "add", "a.zip", "--password", "secret"]).is_err());
        assert!(Cli::try_parse_from(["bitpack", "add", "a.zip", "--password-prompt"]).is_ok());
    }
}
