use bitpack_engine::file_moves;
use std::fs;

#[test]
fn validates_all_conflicts_before_moving_any_item() {
    let root = tempfile::tempdir().unwrap();
    let destination = root.path().join("destination");
    fs::create_dir(&destination).unwrap();
    let one = root.path().join("one.txt");
    let two = root.path().join("two.txt");
    fs::write(&one, b"one").unwrap();
    fs::write(&two, b"two").unwrap();
    fs::write(destination.join("two.txt"), b"keep me").unwrap();
    assert!(file_moves::move_items(&[one.clone(), two.clone()], &destination).is_err());
    assert_eq!(fs::read(one).unwrap(), b"one");
    assert_eq!(fs::read(two).unwrap(), b"two");
    assert!(!destination.join("one.txt").exists());
    assert_eq!(fs::read(destination.join("two.txt")).unwrap(), b"keep me");
}

#[test]
fn rejects_self_descendants_and_overlapping_selections() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("folder");
    let nested = folder.join("nested");
    let destination = root.path().join("destination");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir(&destination).unwrap();
    assert!(file_moves::plan(std::slice::from_ref(&folder), &folder).is_err());
    assert!(file_moves::plan(std::slice::from_ref(&folder), &nested).is_err());
    assert!(file_moves::plan(&[folder, nested], &destination).is_err());
}

#[cfg(windows)]
#[test]
fn moves_multiple_files_and_nonempty_folders_without_changing_content() {
    let root = tempfile::tempdir().unwrap();
    let destination = root.path().join("destination");
    let folder = root.path().join("my folder");
    let source = root.path().join("notes & plans.txt");
    fs::create_dir(&destination).unwrap();
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("inside.txt"), b"inside").unwrap();
    fs::write(&source, b"notes").unwrap();
    let result = file_moves::move_items(&[source.clone(), folder.clone()], &destination).unwrap();
    assert!(result.error.is_none());
    assert_eq!(result.moved.len(), 2);
    assert!(!source.exists());
    assert!(!folder.exists());
    assert_eq!(
        fs::read(destination.join("notes & plans.txt")).unwrap(),
        b"notes"
    );
    assert_eq!(
        fs::read(destination.join("my folder/inside.txt")).unwrap(),
        b"inside"
    );
}

#[cfg(windows)]
#[test]
fn reports_partial_failure_instead_of_losing_completed_move_information() {
    use std::os::windows::fs::OpenOptionsExt;
    let root = tempfile::tempdir().unwrap();
    let destination = root.path().join("destination");
    fs::create_dir(&destination).unwrap();
    let one = root.path().join("one.txt");
    let locked = root.path().join("locked.txt");
    fs::write(&one, b"one").unwrap();
    fs::write(&locked, b"locked").unwrap();
    let _handle = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&locked)
        .unwrap();
    let result = file_moves::move_items(&[one, locked.clone()], &destination).unwrap();
    assert_eq!(result.moved.len(), 1);
    assert!(result.error.is_some());
    assert!(destination.join("one.txt").exists());
    assert!(locked.exists());
}
