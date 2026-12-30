<div align="center">
  <img src="./icon.png" alt="BitPack application icon" width="112" />
  <h1>BitPack</h1>
  <p><strong>Compress. Browse. Extract.</strong></p>
  <p>An independent archive manager with a Rust engine and a focused, tabbed workspace.</p>
  <p>
    <img src="https://img.shields.io/badge/Rust-000000?style=flat-square&amp;logo=rust&amp;logoColor=white" alt="Rust" />
    <img src="https://img.shields.io/badge/Tauri-2-24C8D8?style=flat-square&amp;logo=tauri&amp;logoColor=white" alt="Tauri 2" />
    <img src="https://img.shields.io/badge/React-20232A?style=flat-square&amp;logo=react&amp;logoColor=61DAFB" alt="React" />
    <img src="https://img.shields.io/badge/TypeScript-3178C6?style=flat-square&amp;logo=typescript&amp;logoColor=white" alt="TypeScript" />
  </p>
  <p>
    <img src="https://img.shields.io/badge/Windows-x64-0078D4?style=flat-square" alt="Windows x64" />
    <img src="https://img.shields.io/badge/Linux-targeted-FCC624?style=flat-square&amp;logo=linux&amp;logoColor=black" alt="Linux: targeted, unverified" />
    <img src="https://img.shields.io/badge/Android-experimental-3DDC84?style=flat-square&amp;logo=android&amp;logoColor=white" alt="Android: experimental" />
  </p>
  <p>
    <a href="#features">Features</a> &middot;
    <a href="#supported-archive-formats">Formats</a> &middot;
    <a href="#installation">Installation</a> &middot;
    <a href="#development">Development</a>
  </p>
</div>

---

## Overview

BitPack brings archive creation, extraction, browsing, integrity testing, and conversion into one workspace. A reusable Rust engine handles file processing while the React interface provides folder tabs, a resizable explorer, pinned locations, and keyboard navigation.

Windows x64 is the primary verified desktop target. Android is experimental and currently uses an app-private workspace. This is an early application; see the compatibility and security limits below before using it with important data.

## Features

| Area                | Available functionality                                                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| Archives            | Browse folders inside archives; Compress, Extract Here, Extract To, Test, and convert supported formats.                                |
| Compression         | Format-specific presets, compression levels, LZMA dictionary controls, real solid 7z blocks, and CPU/memory-bounded 7z workers.         |
| Content sampling    | Optionally store ZIP entries when bounded in-memory samples show little compression benefit.                                            |
| Password protection | ZIP/7z AES-256, optional 7z filename encryption, password generation, confirmation, and expiring session passwords.                     |
| File management     | Folder tabs, pinned folders, separate command/location search and folder filtering, path copying, and file-type icons.                  |
| Drag and drop       | Move selected local files/folders onto another folder tab or sidebar folder without overwriting destinations.                           |
| Background work     | Streaming I/O, real byte progress, cooperative cancellation, and verification before publishing a new archive.                          |
| Appearance          | Light/dark themes, compact file rows, and a resizable sidebar with saved preferences.                                                   |
| CLI                 | A separate native executable for create, extract, test, list, info, conversion, SHA-256, and verified benchmarks. See [CLI.md](CLI.md). |

Conversion retains the original archive and requires consent for metadata limitations or removal of encryption. Paths, file contents, and empty directories are preserved; timestamps, original permissions, comments, and format-specific metadata are not.

Archive contents are read-only. Archive editing/deletion, repair, recovery records, split volumes, scheduled backups, and self-extracting archives are not implemented. Memory controls estimate codec allocations; they are not a hard process-memory cap. Cross-drive folder moves are not supported.

## Supported archive formats

| Format                                         | Create | Extract | Test | Encrypt / decrypt                     |
| ---------------------------------------------- | :----: | :-----: | :--: | ------------------------------------- |
| ZIP / ZIP64                                    |  Yes   |   Yes   | Yes  | AES-256; filenames remain visible     |
| 7z                                             |  Yes   |   Yes   | Yes  | AES-256; optional encrypted filenames |
| TAR                                            |  Yes   |   Yes   | Yes* | No                                    |
| TAR + gzip / bzip2 / XZ                        |  Yes   |   Yes   | Yes  | No                                    |
| TAR + Zstandard / LZ4                          |  Yes   |   Yes   | Yes  | No                                    |
| Standalone gzip / bzip2 / XZ / Zstandard / LZ4 |   No   |   Yes   | Yes  | No                                    |

ZIP creation uses Store or Deflate; 7z creation uses LZMA2. TAR.LZ4 uses a fixed fast preset. ZIP-based JAR, WAR, APK, EPUB, and CBZ containers can be read when they use supported ZIP methods; creating a ZIP does not create a valid signed application package.

_Plain TAR validation checks structure and headers, not file-content checksums._ RAR/RAR5, ZIPX, ISO, CAB, ARJ, LZH, and multipart archives are unsupported. Parser support does not guarantee compatibility with every external producer or encryption variant.

Extract To requires a new destination. Extract Here refuses existing top-level names rather than merging folders. Archive creation also refuses to overwrite an existing output.

## Platform support

| Target                | Status       | Scope                                                                       |
| --------------------- | ------------ | --------------------------------------------------------------------------- |
| Windows x64           | Verified     | Native builds and extraction workflows tested; system WebView2 required.    |
| Windows ARM64         | Unverified   | No build/runtime validation; the Explorer extension is x64-only.            |
| Linux x64             | Targeted     | Requires Tauri's Linux dependencies; no Linux build/runtime validation yet. |
| Android x86_64        | Experimental | Debug APK build verified; shared-storage browsing is not implemented.       |
| Android ARM64 / ARMv7 | Targeted     | Build targets exist; not yet verified on these architectures or devices.    |

Android currently operates in its private BitPack workspace. Storage Access Framework integration, Keystore-backed persistent credentials, and device-level workflow validation remain unavailable. A successful APK build is not a claim of complete mobile support.

## Installation

Build from source using the commands below. No public download or release channel has been configured for this repository.

The optional Windows 11 x64 File Explorer integration adds a native **BitPack** submenu with Open, Extract files, Extract to a named folder, and Extract Here. Registration is separate from the application build and requires Developer Mode or a trusted signed package. See [Windows Explorer setup and removal](platform/windows-shell/README.md).

## Keyboard shortcuts

| Shortcut                      | Action                                     |
| ----------------------------- | ------------------------------------------ |
| `Ctrl+O`                      | Open a folder                              |
| `Ctrl+T` / `Ctrl+W`           | Open / close a tab; one tab always remains |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / previous tab                        |
| `Ctrl+K`                      | Search commands and locations              |
| `Alt+D` / `Ctrl+L`            | Edit or copy the current path              |
| `Alt+Left`                    | Go back                                    |
| `Alt+A`                       | Compress selected local files/folders      |
| `Alt+E` / `Alt+T`             | Extract To / test the selected archive     |
| `F3` / `F5`                   | Filter the current folder / refresh        |
| `Ctrl+F`                      | Pin or unpin the current folder            |
| `Ctrl+S`                      | Open settings                              |

In the address field, enter `cmd` to open Command Prompt in an authorized local Windows folder. This action is Windows-specific.

## Technology stack

| Technology                                     | Purpose                                                                              |
| ---------------------------------------------- | ------------------------------------------------------------------------------------ |
| Rust                                           | Streaming archive processing, filesystem operations, validation, and reusable engine |
| Tauri 2                                        | Native application host, scoped IPC, and background task dispatch                    |
| React + TypeScript                             | Feature-based interface and typed native-service boundary                            |
| Vite + Tailwind CSS                            | Frontend tooling and styling, alongside shared CSS components                        |
| Zustand + TanStack Virtual                     | Local preferences and virtualized file rows                                          |
| zip + sevenz-rust2                             | ZIP/ZIP64 and 7z, including supported AES encryption                                 |
| tar, flate2, bzip2, lzma-rust2, zstd, lz4_flex | TAR and compressed stream adapters                                                   |
| clap                                           | Standalone CLI without a graphical WebView                                           |

## Development

### Prerequisites

- [Node.js](https://nodejs.org/en/download) 22.12 or newer and npm.
- [Rust](https://rust-lang.org/tools/install/) 1.93 or newer on the stable toolchain.
- [Tauri system prerequisites](https://v2.tauri.app/start/prerequisites/). Windows development requires MSVC C++ Build Tools, the Windows SDK, and WebView2.
- For Android: [Android Studio](https://developer.android.com/studio), SDK platform 37, an NDK, and a compatible JDK. Configure `ANDROID_HOME` (or `ANDROID_SDK_ROOT`), `NDK_HOME`, and `JAVA_HOME` as needed.

From the repository root:

```sh
npm ci
npm run dev:desktop
```

For Android, start an emulator or connect an authorized device, then run:

```sh
npm run dev:mobile
```

The launcher detects a standard Android Studio SDK on Windows and respects configured SDK/NDK paths. The native Android project is already initialized; do not reinitialize it over the checked-in files.

`npm run dev` starts the browser UI only. `npm run dev:mobile:preview` serves a responsive browser preview on the local network. Neither browser mode provides native filesystem operations.

### Checks

```sh
npm run build
npm run lint
node --test tests/*.test.mjs
npm run test:engine
npm run test:cli
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml --lib
cargo fmt --manifest-path crates/bitpack-engine/Cargo.toml --check
cargo clippy --manifest-path crates/bitpack-engine/Cargo.toml --all-targets -- -D warnings
```

Engine, CLI, and native-host manifests live in separate directories. Reusable tests and verification/benchmark scripts stay in `tests/`, crate test directories, and `scripts/`; generated reports belong in an ignored output directory such as `benchmark-results/`.

## Building

```sh
# Desktop application and platform bundles
npm run tauri -- build

# Desktop executable without packaging
npm run tauri -- build --no-bundle

# Independent native CLI
npm run cli:build

# Experimental Android x86_64 debug APK
npm run tauri -- android build --debug --target x86_64 --apk

# Android release outputs; signing is configured separately
npm run tauri -- android build --apk
npm run tauri -- android build --aab
```

Default desktop outputs are under `src-tauri/target/release/`; CLI output is under `crates/bitpack-engine/target/release/`. Android packages are under `src-tauri/gen/android/app/build/outputs/`. `CARGO_TARGET_DIR` can override Rust output locations. Keep signing keys, local SDK paths, generated packages, and build output out of Git.

For branding changes, `icon.png` is the high-resolution transparent master, `icon-original.png` preserves the original artwork, and `public/icon.png` is the runtime copy. Tauri icon assets can be regenerated with `npm run tauri -- icon icon.png`.

## Project structure

```text
BitPack/
├── src/                    # React/TypeScript frontend
│   ├── app/                # Application composition and commands
│   ├── components/         # Shared fields and dialogs
│   ├── features/           # Explorer, archives, jobs, settings, window
│   └── services/           # Typed native IPC boundary
├── crates/
│   ├── bitpack-engine/     # Reusable Rust archive engine and integration tests
│   └── bitpack-cli/        # Independent command-line application
├── src-tauri/              # Native host, capabilities, and application icons
│   └── gen/android/        # Customized Android source and Gradle wrapper
├── platform/windows-shell/ # Native Explorer extension and setup guide
├── public/                 # Runtime static resources
├── scripts/                # Build, platform, verification, and benchmark tools
└── tests/                  # Frontend helper tests
```

## Security and privacy

File processing runs locally; no upload service or telemetry integration is implemented. Rust authorizes filesystem roots, rejects unsafe extraction paths and links, applies output limits, and verifies newly created archives before publication. Existing destinations are refused rather than overwritten.

Passwords remain session-only, expire after ten minutes, and can be cleared in Settings. Persistent OS credential vaults are not implemented. Conversion uses temporary plaintext storage, and metadata preservation is limited. These controls do not provide an absolute security guarantee; read [SECURITY.md](SECURITY.md) for limits and vulnerability reporting.

## Contributing

Keep changes focused and follow the existing feature-based structure. Include the affected platform, reproduction steps, and relevant checks with a contribution. Add tests for behavior changes, redact private paths/data, and keep generated files and credentials out of commits. Report security-sensitive findings privately as described in [SECURITY.md](SECURITY.md).

## License

A repository-wide license has not yet been finalized. The engine and CLI manifests currently declare MIT, but no project license text is included. The owner needs to confirm the license and its scope before distribution. Third-party components retain their own licenses.
