# BitPack CLI

The standalone `crates/bitpack-cli` binary uses the same Rust engine as the GUI and has no Tauri/WebView dependency. The GUI's Windows Explorer launch arguments remain separate.

```powershell
npm run cli:build
# The standalone output is separate from the graphical bitpack.exe:
.\crates\bitpack-engine\target\release\bitpack.exe --help
npm run cli:dev -- list C:\Archives\backup.7z --json
```

Examples below assume the standalone binary is available as `bitpack`:

```sh
bitpack add backup.7z ./Documents --compression-level 6 --solid 64MiB --threads 2 --memory-limit 512MiB
bitpack add private.7z ./Documents --password-prompt --encrypt-filenames
bitpack add compatible.zip ./Documents --skip-incompressible
bitpack add fast.tar.zst ./Documents --compression-level 3
bitpack add fastest.tar.lz4 ./Documents --compression-level 1
bitpack extract backup.7z --output ./Restored
bitpack extract private.7z --output ./Restored --password-prompt
bitpack extract backup.zip --output ./ExistingFolder --here
bitpack test backup.7z --json
bitpack list backup.7z --json
bitpack info backup.7z --json
bitpack convert backup.zip --output backup.7z --allow-metadata-loss
bitpack convert private.7z --output private.zip --password-prompt --encrypt-output --allow-metadata-loss
bitpack hash example.iso --algorithm sha256
bitpack benchmark ./ReproducibleDataset --json
```

`add` without sources creates an empty archive. Creation always verifies before publication. Existing output is refused. `extract` requires a new folder unless `--here` is explicitly supplied; existing names are never overwritten/merged.

## Supported configuration

- Formats: ZIP, 7z, TAR, TAR.GZ, TAR.BZ2, TAR.XZ, TAR.ZST, TAR.LZ4. `--format` must match the actual output extension.
- Levels: 0-9. ZIP level 0 uses Store; 1-9 use Deflate. Plain TAR stores data. LZ4 has a fixed fast preset and requires level 1. Zstandard exposes levels 0-9 in this increment.
- `--threads`: 1-64 requested workers for 7z; bounded by available CPUs and estimated codec/buffer memory. Other adapters currently require one worker.
- `--memory-limit`: 32-4096 MiB codec budget. LZMA dictionaries reduce automatically when not explicitly set. Explicit dictionaries that exceed the budget fail. This is an allocation estimate, not an OS process RSS limit.
- `--dictionary-size`: power of two, 64 KiB-64 MiB, for 7z/XZ.
- `--solid [SIZE]`: real 7z solid blocks, default 64 MiB if the flag has no size. Blocks cap at 256 files, group extensions, and stream lazily. A larger individual file gets its own block. Omit the flag for non-solid.
- `--skip-incompressible`: ZIP only; compares bounded in-memory Deflate samples and chooses Store when savings are under 2%. Extensions do not decide the result.
- Sizes use integer bytes or B/KB/MB/GB (decimal), KiB/MiB/GiB (binary). Overflow and unsupported combinations fail.
- `--json`: structured result on stdout and structured operation failures on stderr. Clap usage errors retain clap's standard stderr output.
- `--quiet`: suppresses progress and successful human output. JSON output remains available with `--json`.

## Passwords and conversion

Passwords are read from a non-echoing terminal, never ordinary command-line arguments. New passwords require confirmation. Owned Rust strings use zeroizing buffers. No persistent CLI password store is created.

Conversion retains the original archive, verifies the new archive, and requires `--allow-metadata-loss`: current conversion preserves paths, file contents and empty directories, but not timestamps, permissions, comments or other format-specific metadata. Private temporary files are needed for the current seekable writer APIs. A conservative free-space preflight covers staging plus output.

Use `--encrypt-output` to protect converted output. Removing source encryption additionally requires explicit `--allow-decrypt`; it is never silent. `--password-prompt` supplies the source password. RAR conversion is unavailable because no RAR reader has been added.

## Exit codes

| Code | Meaning                                                                                 |
| ---- | --------------------------------------------------------------------------------------- |
| 0    | Requested operation completed                                                           |
| 1    | Filesystem, archive, verification, unsupported configuration or other operation failure |
| 2    | Command syntax/argument parsing failure                                                 |
| 3    | Recognized missing/incorrect password error                                             |
| 130  | Cooperative cancellation through Ctrl+C                                                 |

An encrypted archive with damaged data may be indistinguishable from a wrong password; other integrity failures use exit 1. Passwords never appear in result/error JSON.

## Measurements and remaining commands

`benchmark` requires a release build and an explicit dataset directory. It measures ZIP creation including verification and extraction, then compares every file using SHA-256. Missing/extra restored entries fail verification. JSON explicitly leaves unmeasured CPU/peak-memory fields null. Measurements depend on the dataset and settings and do not establish an overall speed advantage. Save generated verification/benchmark reports under an ignored directory such as `benchmark-results/`. Reusable comparison and verification tools are in `scripts/`.

Backup, recovery, volume, repair, self-extractor and antivirus commands are not exposed because those backends are not implemented. Unsupported flags such as plaintext `--password`, `--overwrite` or `--split-size` are rejected rather than ignored. Managed policies, include/exclude rules, timestamp restoration and headless scheduling remain incomplete.
