use bitpack_engine::{archives, jobs::Control};
use std::{
    fs::{self, File},
    io::{Cursor, Write},
    sync::atomic::AtomicBool,
};

#[test]
fn every_compression_format_lists_verifies_and_extracts_files_and_empty_folders() {
    for extension in [
        "zip", "7z", "tar", "tar.gz", "tar.bz2", "tar.xz", "tar.zst", "tar.lz4",
    ] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("project");
        fs::create_dir_all(source.join("empty")).unwrap();
        fs::write(source.join("notes.txt"), b"Archive roundtrip\n").unwrap();
        let output = root.path().join(format!("Archive.{extension}"));
        let cancelled = AtomicBool::new(false);
        let mut control = Control::new(&cancelled, &|_| {});
        archives::create(
            std::slice::from_ref(&source),
            &output,
            if extension == "tar.lz4" { 1 } else { 3 },
            &mut control,
        )
        .unwrap_or_else(|error| panic!("{extension}: {error}"));
        let entries = archives::list(&output).unwrap();
        assert!(
            entries
                .iter()
                .any(|entry| entry.name.trim_end_matches('/') == "project/empty" && entry.is_dir),
            "{extension}"
        );
        assert!(
            entries
                .iter()
                .any(|entry| entry.name == "project/notes.txt"),
            "{extension}"
        );
        archives::test(&output, &mut control).unwrap();
        let destination = root.path().join("extracted");
        archives::extract(&output, &destination, &mut control).unwrap();
        assert_eq!(
            fs::read(destination.join("project/notes.txt")).unwrap(),
            b"Archive roundtrip\n",
            "{extension}"
        );
        assert!(destination.join("project/empty").is_dir());
        assert!(archives::extract(&output, &destination, &mut control).is_err());
        assert!(archives::create(&[source], &output, 3, &mut control).is_err());
    }
}

#[test]
fn standalone_gzip_bzip2_and_xz_are_extracted_as_single_files() {
    let root = tempfile::tempdir().unwrap();
    let content = b"Single compressed stream";
    for extension in ["gz", "bz2", "xz"] {
        let output = root.path().join(format!("notes.txt.{extension}"));
        let file = File::create(&output).unwrap();
        match extension {
            "gz" => {
                let mut writer = flate2::write::GzEncoder::new(file, flate2::Compression::fast());
                writer.write_all(content).unwrap();
                writer.finish().unwrap();
            }
            "bz2" => {
                let mut writer = bzip2::write::BzEncoder::new(file, bzip2::Compression::fast());
                writer.write_all(content).unwrap();
                writer.finish().unwrap();
            }
            _ => {
                let mut writer =
                    lzma_rust2::XzWriter::new(file, lzma_rust2::XzOptions::with_preset(1)).unwrap();
                writer.write_all(content).unwrap();
                writer.finish().unwrap();
            }
        }
        let entries = archives::list(&output).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "notes.txt");
        assert_eq!(entries[0].size, content.len() as u64);
        let cancelled = AtomicBool::new(false);
        let mut control = Control::new(&cancelled, &|_| {});
        let destination = root.path().join(extension);
        archives::extract(&output, &destination, &mut control).unwrap();
        assert_eq!(fs::read(destination.join("notes.txt")).unwrap(), content);
    }
}

#[test]
fn extract_here_publishes_contents_and_refuses_all_name_conflicts() {
    for extension in ["zip", "7z", "tar.gz"] {
        let root = tempfile::tempdir().unwrap();
        let one = root.path().join("one.txt");
        let two = root.path().join("two.txt");
        fs::write(&one, b"one").unwrap();
        fs::write(&two, b"two").unwrap();
        let output = root.path().join(format!("archive.{extension}"));
        let cancelled = AtomicBool::new(false);
        let mut control = Control::new(&cancelled, &|_| {});
        archives::create(&[one, two], &output, 1, &mut control).unwrap();
        let destination = root.path().join("here");
        fs::create_dir(&destination).unwrap();
        fs::write(destination.join("two.txt"), b"keep existing").unwrap();
        assert!(archives::extract_here(&output, &destination, &mut control).is_err());
        assert!(!destination.join("one.txt").exists());
        assert_eq!(
            fs::read(destination.join("two.txt")).unwrap(),
            b"keep existing"
        );
        fs::remove_file(destination.join("two.txt")).unwrap();
        archives::extract_here(&output, &destination, &mut control).unwrap();
        assert_eq!(fs::read(destination.join("one.txt")).unwrap(), b"one");
        assert_eq!(fs::read(destination.join("two.txt")).unwrap(), b"two");
        assert_eq!(fs::read_dir(destination).unwrap().count(), 2);
    }
}

#[test]
fn seven_zip_traversal_and_case_collisions_are_rejected_before_publication() {
    for names in [vec!["../escape.txt"], vec!["Folder/a.txt", "folder/b.txt"]] {
        let root = tempfile::tempdir().unwrap();
        let output = root.path().join("unsafe.7z");
        let mut writer = sevenz_rust2::ArchiveWriter::create(&output).unwrap();
        for name in names {
            writer
                .push_archive_entry(
                    sevenz_rust2::ArchiveEntry::new_file(name),
                    Some(Cursor::new(b"unsafe")),
                )
                .unwrap();
        }
        writer.finish().unwrap();
        let cancelled = AtomicBool::new(false);
        let mut control = Control::new(&cancelled, &|_| {});
        let destination = root.path().join("extracted");
        assert!(archives::extract(&output, &destination, &mut control).is_err());
        assert!(!destination.exists());
        assert!(!root.path().join("escape.txt").exists());
    }
}

#[test]
fn tar_traversal_links_and_oversized_headers_are_rejected() {
    for (name, kind, size) in [
        ("../escape.txt", tar::EntryType::Regular, 0),
        ("link", tar::EntryType::Symlink, 0),
        ("huge", tar::EntryType::Regular, 21 * 1024 * 1024 * 1024),
    ] {
        let root = tempfile::tempdir().unwrap();
        let output = root.path().join("unsafe.tar");
        let mut header = tar::Header::new_gnu();
        header.set_size(size);
        header.set_mode(0o644);
        header.set_entry_type(kind);
        header.as_mut_bytes()[..name.len()].copy_from_slice(name.as_bytes());
        header.set_cksum();
        let mut file = File::create(&output).unwrap();
        file.write_all(header.as_bytes()).unwrap();
        file.write_all(&[0; 1024]).unwrap();
        drop(file);
        let cancelled = AtomicBool::new(false);
        let mut control = Control::new(&cancelled, &|_| {});
        let destination = root.path().join("out");
        assert!(archives::extract(&output, &destination, &mut control).is_err());
        assert!(!destination.exists());
        assert!(!root.path().join("escape.txt").exists());
    }
}

#[test]
fn damaged_compressed_tar_trailers_are_rejected_without_publishing_files() {
    for extension in ["tar.gz", "tar.bz2", "tar.xz", "tar.zst", "tar.lz4"] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("notes.txt");
        fs::write(&source, b"Checksum validation").unwrap();
        let output = root.path().join(format!("archive.{extension}"));
        let cancelled = AtomicBool::new(false);
        let mut control = Control::new(&cancelled, &|_| {});
        archives::create(&[source], &output, 1, &mut control).unwrap();
        let mut bytes = fs::read(&output).unwrap();
        bytes.truncate(bytes.len() - 4);
        fs::write(&output, bytes).unwrap();
        assert!(
            archives::test(&output, &mut control).is_err(),
            "{extension}"
        );
        let destination = root.path().join("extracted");
        assert!(archives::extract(&output, &destination, &mut control).is_err());
        assert!(!destination.exists());
    }
}

#[test]
fn cancellation_does_not_publish_any_new_archive_format() {
    for extension in ["7z", "tar", "tar.gz", "tar.bz2", "tar.xz"] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source.txt");
        fs::write(&source, b"content").unwrap();
        let output = root.path().join(format!("archive.{extension}"));
        let cancelled = AtomicBool::new(true);
        let mut control = Control::new(&cancelled, &|_| {});
        assert!(archives::create(&[source], &output, 1, &mut control).is_err());
        assert!(!output.exists());
    }
}
