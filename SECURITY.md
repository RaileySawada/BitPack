# Security

## Implemented controls

- ZIP, 7z, TAR and compressed-stream parser validation; unsupported formats fail explicitly.
- Extraction into an isolated temporary directory, published only after successful complete reads and flushes.
- Extract To requires a new directory. Extract Here preflights every top-level name in the current folder. Existing data is never merged or overwritten. Publication claims new names and rolls back owned paths on handled failures.
- Archive creation uses a same-parent temporary file, full integrity verification and no-clobber publication. Sources are never deleted.
- Cancellation checks during streaming reads and between entries; temporary artifacts use RAII cleanup on handled errors/cancellation.
- Extraction rejects traversal, absolute paths, backslash traversal, alternate-data-stream syntax, Windows reserved names, trailing spaces/dots, symlinks and duplicate full paths ignoring case.
- Limits: 100,000 archive entries, 64 path components, 4096 path characters, 20 GiB total streamed extracted/tested output; ZIP entries over 1 MiB with expansion ratio greater than 1000 are refused during extraction. TAR/stream adapters additionally bound decoded metadata/trailing data to 128 MiB beyond the output quota; 7z/XZ decoder dictionaries are limited to 256 MiB; Zstandard frame windows are limited to 64 MiB.
- Source links/reparse points are refused during creation; filesystem navigation skips them.
- Tauri permits operations only under the home directory or native-picker-granted roots. Canonicalized paths are checked in Rust.
- No automatic execution, raw HTML preview, password persistence, remote web content, or binary IPC. CSP restricts resources to local app content and IPC.

## Known limitations

This is not a security-audited production release. Hostile local processes concurrently replacing paths are outside the current filesystem isolation model. The public archive facade claims output names without overwrite; the legacy ZIP adapter is only published through this facade in the desktop app. Canonicalization also cannot prevent all path replacement races. Use a trusted, private destination parent. Crash/power-loss durability and stale-temp recovery are not guaranteed. Conversion preflights estimated temporary/output space; ordinary creation/extraction still lack a general disk-space preflight. Output quotas remain fixed.

The ZIP parser loads central-directory metadata before application entry-count checks; parser allocation limits and adversarial memory fuzzing remain necessary. Ancestor case collisions are rejected and tested. Unicode-normalization collisions still need additional coverage. CRC checks are not cryptographic signatures. Timestamp/permission restoration and nested extraction are not implemented.

Android SAF/content URI permissions, platform ACL isolation, signed updates, antivirus hooks and full dependency/license audits remain pending. Explorer integration is optional and explicitly registered per user. Its COM surrogate only builds menus and launches BitPack using directly quoted process arguments. A shell launch grants the selected canonical archive's parent for that process. It does not change default associations, enable Developer Mode, or install certificates.

Report security findings privately to the project owner; no public security contact has been configured yet.

## Encryption and session passwords

ZIP AES-256 and 7z AES-256/header encryption use the established archive libraries. No custom cipher, KDF, password recovery or cracking is implemented. ZIP filenames remain public. Incorrect passwords and damaged encrypted content cannot always be distinguished; the error says both. No output is published after failed decryption/verification. Encryption is not a general authenticity/signature guarantee.

Native session storage holds at most 32 passwords in zeroizing owned buffers, addressed by random 192-bit IDs. Access expires after ten minutes; a background sweep erases expired entries within another 15 seconds. Settings can remove labels or clear all entries. An already-running operation owns a temporary copy and is not revoked by clearing the session. No OS persistent vault or plaintext persistence fallback is implemented.

Passwords pass once from the form to the credential IPC, then operation IPC uses IDs. Forms clear submitted password/confirmation state. JavaScript/WebView and IPC copies are managed by their runtimes and cannot be guaranteed erased by Rust zeroization. Passwords are excluded from persisted settings and normal logs. CLI uses non-echoing terminal prompts, rejects ordinary plaintext password arguments, and zeroizes its owned password buffers. Labels are not secrets.

Compression settings estimate codec allocations and reduce automatic dictionaries/workers within that estimate; they do not enforce an operating-system process-memory cap. Parser allocations still require hostile-input memory testing. Adaptive ZIP sampling reads at most three 64 KiB samples per file in memory and never writes plaintext sample files.

Conversion requires explicit metadata-loss consent and separate consent for unencrypted output from encrypted input. Its temporary extracted data is plaintext inside the process-owned staging directory. Secure deletion, encryption of temporary storage and power-loss cleanup are not guaranteed; use a trusted private output parent on encrypted storage where needed.
