//! Optional local interoperability check. The password is a public test fixture.
use bitpack_engine::{archives, jobs::Control, options::CompressionOptions};
use std::{fs, path::Path, process::Command, sync::atomic::AtomicBool};

const PASSWORD: &str = "public-interop-fixture-only";

fn seven_zip(tool: &Path, arguments: &[String], directory: &Path) {
    let output = Command::new(tool)
        .args(arguments)
        .current_dir(directory)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "7-Zip interoperability failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
#[ignore = "requires BITPACK_INTEROP_7ZIP pointing to a local 7z executable"]
fn encrypted_archives_are_readable_in_both_directions() {
    let tool = std::env::var_os("BITPACK_INTEROP_7ZIP").expect("set BITPACK_INTEROP_7ZIP");
    let tool = Path::new(&tool);
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("notes.txt");
    fs::write(&source, b"Independent encrypted archive interoperability.").unwrap();
    let cancelled = AtomicBool::new(false);
    let mut control = Control::new(&cancelled, &|_| {});
    for (extension, headers) in [("zip", false), ("7z", false), ("7z", true)] {
        let tag = format!("{extension}-{headers}");
        let ours = root.path().join(format!("ours-{tag}.{extension}"));
        archives::create_configured(
            std::slice::from_ref(&source),
            &ours,
            &CompressionOptions {
                level: 1,
                encrypt_headers: headers,
                ..Default::default()
            },
            Some(PASSWORD),
            &mut control,
        )
        .unwrap();
        let restored = root.path().join(format!("external-{tag}"));
        seven_zip(
            tool,
            &[
                "x".into(),
                "-y".into(),
                "-bd".into(),
                format!("-p{PASSWORD}"),
                format!("-o{}", restored.display()),
                ours.to_string_lossy().into_owned(),
            ],
            root.path(),
        );
        assert_eq!(
            fs::read(restored.join("notes.txt")).unwrap(),
            fs::read(&source).unwrap()
        );

        let theirs = root.path().join(format!("theirs-{tag}.{extension}"));
        let mut arguments = vec![
            "a".into(),
            format!("-t{extension}"),
            "-bd".into(),
            format!("-p{PASSWORD}"),
        ];
        if extension == "zip" {
            arguments.push("-mem=AES256".into());
        } else {
            arguments.push(format!("-mhe={}", if headers { "on" } else { "off" }));
        }
        arguments.extend([theirs.to_string_lossy().into_owned(), "notes.txt".into()]);
        seven_zip(tool, &arguments, root.path());
        archives::test_with_password(&theirs, Some(PASSWORD), &mut control).unwrap();
        let restored = root.path().join(format!("engine-{tag}"));
        archives::extract_with_password(&theirs, &restored, Some(PASSWORD), &mut control).unwrap();
        assert_eq!(
            fs::read(restored.join("notes.txt")).unwrap(),
            fs::read(&source).unwrap()
        );
    }
}
