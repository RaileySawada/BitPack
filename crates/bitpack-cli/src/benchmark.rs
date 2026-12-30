use bitpack_engine::{Error, Result, archives, jobs::Control};
use serde_json::{Value, json};
use std::{fs, path::Path, time::Instant};

pub fn run(directory: &Path, level: i64, control: &mut Control<'_>) -> Result<Value> {
    if cfg!(debug_assertions) {
        return Err(Error::Invalid(
            "Run a release build for benchmark measurements.".into(),
        ));
    }
    let directory = directory.canonicalize()?;
    if !directory.is_dir() {
        return Err(Error::Invalid(
            "Benchmark input must be a directory.".into(),
        ));
    }
    let parent = directory
        .parent()
        .ok_or_else(|| Error::Invalid("Use a named directory with a writable parent.".into()))?;
    let temporary = tempfile::tempdir_in(parent)?;
    let output = temporary.path().join("benchmark.zip");
    let started = Instant::now();
    archives::create(std::slice::from_ref(&directory), &output, level, control)?;
    let create_seconds = started.elapsed().as_secs_f64();
    let restored = temporary.path().join("restored");
    let started = Instant::now();
    archives::extract(&output, &restored, control)?;
    let extract_seconds = started.elapsed().as_secs_f64();
    let restored = restored.join(
        directory
            .file_name()
            .ok_or_else(|| Error::Invalid("Input directory needs a name.".into()))?,
    );
    let (count, bytes) = compare(&directory, &restored, control)?;
    Ok(
        json!({"version":env!("CARGO_PKG_VERSION"),"os":std::env::consts::OS,"architecture":std::env::consts::ARCH,
        "dataset":directory,"format":"ZIP","algorithm":if level == 0 {"Store"} else {"Deflate"},"level":level,"workers":1,
        "files":count,"inputBytes":bytes,"archiveBytes":output.metadata()?.len(),
        "createAndVerifySeconds":create_seconds,"extractSeconds":extract_seconds,"sha256RoundtripVerified":true,
        "peakMemoryBytes":null,"cpuSeconds":null,"comparisonTool":null}),
    )
}
fn compare(source: &Path, destination: &Path, control: &mut Control<'_>) -> Result<(u64, u64)> {
    if fs::read_dir(source)?.count() != fs::read_dir(destination)?.count() {
        return Err(Error::Invalid("Benchmark entry count mismatch.".into()));
    }
    let mut files = 0;
    let mut bytes = 0;
    for entry in fs::read_dir(source)? {
        control.check()?;
        let entry = entry?;
        let target = destination.join(entry.file_name());
        let metadata = fs::symlink_metadata(entry.path())?;
        if metadata.is_dir() {
            let (count, size) = compare(&entry.path(), &target, control)?;
            files += count;
            bytes += size;
        } else {
            if super::hash(&entry.path(), control)? != super::hash(&target, control)? {
                return Err(Error::Invalid("Benchmark SHA-256 mismatch.".into()));
            }
            files += 1;
            bytes += metadata.len();
        }
    }
    Ok((files, bytes))
}
