use bitpack_engine::{archive, jobs::Control};
use std::{fs, sync::atomic::AtomicBool};

#[test]
fn compression_choice_writes_store_or_deflate_and_roundtrips() {
    for (level, method) in [
        (0, zip::CompressionMethod::Stored),
        (6, zip::CompressionMethod::Deflated),
    ] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("notes.txt");
        let contents = b"Compression choice must preserve every byte.";
        fs::write(&source, contents).unwrap();
        let output = root.path().join("Archive.ZIP");
        let cancelled = AtomicBool::new(false);
        let mut control = Control::new(&cancelled, &|_| {});
        archive::create(&[source], &output, level, &mut control).unwrap();
        let mut zip = zip::ZipArchive::new(fs::File::open(&output).unwrap()).unwrap();
        assert_eq!(zip.by_index(0).unwrap().compression(), method);
        drop(zip);
        archive::test(&output, &mut control).unwrap();
        let destination = root.path().join("restored");
        archive::extract(&output, &destination, &mut control).unwrap();
        assert_eq!(fs::read(destination.join("notes.txt")).unwrap(), contents);
    }
}

#[test]
fn roundtrip_preserves_content_and_refuses_overwrite() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("hello.txt");
    fs::write(&source, b"BitPack integrity test").unwrap();
    let output = root.path().join("test.zip");
    let cancelled = AtomicBool::new(false);
    let mut control = Control::new(&cancelled, &|_| {});
    archive::create(&[source], &output, 6, &mut control).unwrap();
    assert_eq!(archive::list(&output).unwrap()[0].name, "hello.txt");
    archive::test(&output, &mut control).unwrap();
    let destination = root.path().join("extracted");
    archive::extract(&output, &destination, &mut control).unwrap();
    assert_eq!(
        fs::read(destination.join("hello.txt")).unwrap(),
        b"BitPack integrity test"
    );
    assert!(archive::extract(&output, &destination, &mut control).is_err());
}

#[test]
fn cancellation_does_not_publish_output() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("hello.txt");
    fs::write(&source, b"test").unwrap();
    let output = root.path().join("cancel.zip");
    let cancelled = AtomicBool::new(true);
    let mut control = Control::new(&cancelled, &|_| {});
    assert!(archive::create(&[source], &output, 6, &mut control).is_err());
    assert!(!output.exists());
}

fn make_zip(path: &std::path::Path, names: &[&str]) {
    use std::io::Write;
    let mut writer = zip::ZipWriter::new(fs::File::create(path).unwrap());
    for name in names {
        writer
            .start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(b"untrusted data").unwrap();
    }
    writer.finish().unwrap();
}

#[test]
fn rejects_traversal_and_case_collisions_without_publishing() {
    for names in [
        vec!["../escape.txt"],
        vec!["hello.txt", "HELLO.txt"],
        vec!["Folder/one.txt", "folder/two.txt"],
        vec!["CON.txt"],
    ] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("unsafe.zip");
        make_zip(&source, &names);
        let destination = root.path().join("output");
        let cancelled = AtomicBool::new(false);
        let mut control = Control::new(&cancelled, &|_| {});
        assert!(archive::extract(&source, &destination, &mut control).is_err());
        assert!(!destination.exists());
        assert!(!root.path().join("escape.txt").exists());
    }
}

#[test]
fn streaming_copy_enforces_limits_even_without_trusted_metadata() {
    let cancelled = AtomicBool::new(false);
    let mut control = Control::new(&cancelled, &|_| {});
    let mut input = std::io::Cursor::new(vec![0_u8; 200_000]);
    let mut output = Vec::new();
    assert!(
        control
            .copy(&mut input, &mut output, "bomb", 100_000)
            .is_err()
    );
    assert!(output.len() <= 100_000);
}

#[test]
fn refuses_output_inside_selected_source_directory() {
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("nested.zip");
    let cancelled = AtomicBool::new(false);
    let mut control = Control::new(&cancelled, &|_| {});
    assert!(archive::create(&[root.path().to_path_buf()], &output, 6, &mut control).is_err());
    assert!(!output.exists());
}

#[test]
fn corrupted_content_fails_integrity_and_is_not_published() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("corrupt.zip");
    make_zip(&source, &["content.txt"]);
    let offset = {
        let mut reader = zip::ZipArchive::new(fs::File::open(&source).unwrap()).unwrap();
        reader.by_index(0).unwrap().data_start().unwrap() as usize
    };
    let mut bytes = fs::read(&source).unwrap();
    bytes[offset] ^= 0xff;
    fs::write(&source, bytes).unwrap();
    let cancelled = AtomicBool::new(false);
    let mut control = Control::new(&cancelled, &|_| {});
    assert!(archive::test(&source, &mut control).is_err());
    let destination = root.path().join("output");
    assert!(archive::extract(&source, &destination, &mut control).is_err());
    assert!(!destination.exists());
}

#[test]
fn symbolic_archive_links_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("link.zip");
    let mut writer = zip::ZipWriter::new(fs::File::create(&source).unwrap());
    writer
        .add_symlink(
            "link",
            "../outside",
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
    writer.finish().unwrap();
    let cancelled = AtomicBool::new(false);
    let mut control = Control::new(&cancelled, &|_| {});
    let destination = root.path().join("output");
    assert!(archive::extract(&source, &destination, &mut control).is_err());
    assert!(!destination.exists());
}
