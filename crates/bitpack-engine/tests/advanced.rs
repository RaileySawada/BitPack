use bitpack_engine::{
    archives,
    jobs::Control,
    options::{CompressionAlgorithm, CompressionOptions, MIB},
};
use std::{fs, sync::atomic::AtomicBool};

#[test]
fn encrypted_zip_and_seven_zip_require_correct_password_and_do_not_publish_failures() {
    for (extension, headers) in [("zip", false), ("7z", false), ("7z", true)] {
        let folder = tempfile::tempdir().unwrap();
        let source = folder.path().join("notes.txt");
        fs::write(&source, b"Private archive fixture").unwrap();
        let output = folder.path().join(format!("private.{extension}"));
        let cancelled = AtomicBool::new(false);
        let mut control = Control::new(&cancelled, &|_| {});
        let options = CompressionOptions {
            level: 1,
            encrypt_headers: headers,
            ..Default::default()
        };
        archives::create_configured(
            &[source],
            &output,
            &options,
            Some("test-password"),
            &mut control,
        )
        .unwrap();
        assert!(matches!(
            archives::test(&output, &mut control),
            Err(bitpack_engine::Error::PasswordRequired)
        ));
        let wrong = archives::test_with_password(&output, Some("incorrect"), &mut control);
        assert!(
            matches!(wrong, Err(bitpack_engine::Error::InvalidPassword)),
            "incorrect password should be distinguishable for {extension} headers={headers}: {wrong:?}"
        );
        let failed = folder.path().join("failed");
        assert!(
            archives::extract_with_password(&output, &failed, Some("incorrect"), &mut control)
                .is_err()
        );
        assert!(!failed.exists());
        archives::test_with_password(&output, Some("test-password"), &mut control).unwrap();
        let destination = folder.path().join("restored");
        archives::extract_with_password(&output, &destination, Some("test-password"), &mut control)
            .unwrap();
        assert_eq!(
            fs::read(destination.join("notes.txt")).unwrap(),
            b"Private archive fixture"
        );
        if headers {
            assert!(archives::list(&output).is_err());
        }
        assert_eq!(
            archives::list_with_password(&output, Some("test-password"))
                .unwrap()
                .len(),
            1
        );
    }
}

#[test]
fn solid_archives_share_real_blocks_and_preserve_empty_files() {
    let folder = tempfile::tempdir().unwrap();
    let sources: Vec<_> = (0..5)
        .map(|index| {
            let path = folder.path().join(format!("{index}.txt"));
            fs::write(&path, if index == 0 { "" } else { "related text" }).unwrap();
            path
        })
        .collect();
    let output = folder.path().join("solid.7z");
    let cancelled = AtomicBool::new(false);
    let mut control = Control::new(&cancelled, &|_| {});
    let options = CompressionOptions {
        level: 1,
        solid_block_size: Some(16 * MIB),
        threads: 2,
        ..Default::default()
    };
    archives::create_configured(&sources, &output, &options, None, &mut control).unwrap();
    let reader =
        sevenz_rust2::ArchiveReader::open(&output, sevenz_rust2::Password::empty()).unwrap();
    assert_eq!(reader.archive().blocks.len(), 1);
    let destination = folder.path().join("restored");
    archives::extract(&output, &destination, &mut control).unwrap();
    for source in sources {
        assert_eq!(
            fs::read(&source).unwrap(),
            fs::read(destination.join(source.file_name().unwrap())).unwrap()
        );
    }
}

#[test]
fn incompatible_algorithms_and_resource_requests_are_rejected() {
    let bad = CompressionOptions {
        algorithm: Some(CompressionAlgorithm::Lzma2),
        ..Default::default()
    };
    assert!(
        bad.validate(std::path::Path::new("file.zip"), false)
            .is_err()
    );
    let bad = CompressionOptions {
        memory_limit: 32 * MIB,
        dictionary_size: Some(64 * MIB),
        ..Default::default()
    };
    assert!(
        bad.validate(std::path::Path::new("file.7z"), false)
            .is_err()
    );
    let bad = CompressionOptions {
        encrypt_headers: true,
        ..Default::default()
    };
    assert!(
        bad.validate(std::path::Path::new("file.zip"), true)
            .is_err()
    );
    assert!(
        CompressionOptions::default()
            .validate(std::path::Path::new("file.tar"), true)
            .is_err()
    );
    let bounded = CompressionOptions {
        level: 9,
        threads: 64,
        memory_limit: 128 * MIB,
        ..Default::default()
    }
    .validate(std::path::Path::new("file.7z"), false)
    .unwrap();
    assert!(bounded.dictionary_size.unwrap() < 64 * MIB);
    assert!(bounded.threads <= std::thread::available_parallelism().unwrap().get());
}

#[test]
fn empty_archives_roundtrip_in_every_creation_format() {
    for extension in [
        "zip", "7z", "tar", "tar.gz", "tar.bz2", "tar.xz", "tar.zst", "tar.lz4",
    ] {
        let folder = tempfile::tempdir().unwrap();
        let output = folder.path().join(format!("empty.{extension}"));
        let cancelled = AtomicBool::new(false);
        let mut control = Control::new(&cancelled, &|_| {});
        archives::create(&[], &output, 1, &mut control)
            .unwrap_or_else(|e| panic!("{extension}: {e}"));
        assert!(archives::list(&output).unwrap().is_empty(), "{extension}");
        let destination = folder.path().join("out");
        archives::extract(&output, &destination, &mut control).unwrap();
        assert_eq!(fs::read_dir(destination).unwrap().count(), 0);
    }
}

#[test]
fn conversion_preserves_paths_and_requires_explicit_metadata_and_decryption_consent() {
    use bitpack_engine::conversion::{self, ConversionRequest};
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("data");
    fs::create_dir_all(source.join("empty")).unwrap();
    fs::write(source.join("file.txt"), b"conversion fixture").unwrap();
    let archive = folder.path().join("source.zip");
    let cancelled = AtomicBool::new(false);
    let mut control = Control::new(&cancelled, &|_| {});
    let options = CompressionOptions::for_level(1);
    archives::create_configured(&[source], &archive, &options, Some("secret"), &mut control)
        .unwrap();
    for extension in [
        "zip", "7z", "tar", "tar.gz", "tar.bz2", "tar.xz", "tar.zst", "tar.lz4",
    ] {
        let output = folder.path().join(format!("converted.{extension}"));
        for (metadata, decrypt) in [(false, true), (true, false)] {
            assert!(
                conversion::convert(
                    ConversionRequest {
                        source: &archive,
                        output: &output,
                        compression: &options,
                        source_password: Some("secret"),
                        output_password: None,
                        allow_decrypt: decrypt,
                        allow_metadata_loss: metadata
                    },
                    &mut control
                )
                .is_err()
            );
            assert!(!output.exists());
        }
        let report = conversion::convert(
            ConversionRequest {
                source: &archive,
                output: &output,
                compression: &options,
                source_password: Some("secret"),
                output_password: None,
                allow_decrypt: true,
                allow_metadata_loss: true,
            },
            &mut control,
        )
        .unwrap();
        assert!(report.source_retained);
        let restored = folder.path().join(extension);
        archives::extract(&output, &restored, &mut control).unwrap();
        assert_eq!(
            fs::read(restored.join("data/file.txt")).unwrap(),
            b"conversion fixture"
        );
        assert!(restored.join("data/empty").is_dir());
        assert!(archive.exists());
    }
}

#[test]
fn sampling_uses_content_instead_of_filename_extensions() {
    let folder = tempfile::tempdir().unwrap();
    let compressible = folder.path().join("actually-text.mp4");
    let incompressible = folder.path().join("actually-random.txt");
    fs::write(&compressible, vec![b'A'; 256 * 1024]).unwrap();
    let mut random = vec![0; 256 * 1024];
    getrandom::fill(&mut random).unwrap();
    fs::write(&incompressible, random).unwrap();
    let output = folder.path().join("sampled.zip");
    let cancelled = AtomicBool::new(false);
    let mut control = Control::new(&cancelled, &|_| {});
    let options = CompressionOptions {
        adaptive: true,
        ..Default::default()
    };
    archives::create_configured(
        &[compressible, incompressible],
        &output,
        &options,
        None,
        &mut control,
    )
    .unwrap();
    let mut archive = zip::ZipArchive::new(fs::File::open(output).unwrap()).unwrap();
    assert_eq!(
        archive.by_index(0).unwrap().compression(),
        zip::CompressionMethod::Deflated
    );
    assert_eq!(
        archive.by_index(1).unwrap().compression(),
        zip::CompressionMethod::Stored
    );
}
