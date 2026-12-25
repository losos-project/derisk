//! Moving files to the trash.

use std::{fs, path::Path};

use derisk_files::Trash;

use super::TempDir;

#[test]
fn trash_tightens_directories_an_earlier_version_made() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new("trash-upgrade");
    for sub in ["Trash/files", "Trash/info"] {
        fs::create_dir_all(dir.0.join(sub)).unwrap();
    }
    for sub in ["Trash", "Trash/files", "Trash/info"] {
        fs::set_permissions(dir.0.join(sub), fs::Permissions::from_mode(0o755)).unwrap();
    }
    let file = dir.file("a.txt", 1);
    Trash::at(dir.0.join("Trash")).put(&file).unwrap();
    for sub in ["Trash", "Trash/files", "Trash/info"] {
        let mode = fs::metadata(dir.0.join(sub)).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700, "{sub}");
    }
}

#[test]
fn trash_records_the_original_path() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new("trash");
    let trash = Trash::at(dir.0.join("Trash"));
    let first = dir.file("my file%.txt", 1);
    let stored = trash.put(&first).unwrap();
    assert_eq!(stored, dir.0.join("Trash/files/my file%.txt"));
    let info = fs::read_to_string(dir.0.join("Trash/info/my file%.txt.trashinfo")).unwrap();
    assert!(info.starts_with("[Trash Info]\nPath="));
    assert!(info.contains("my%20file%25.txt\n"), "{info}");
    assert!(info.contains("DeletionDate="));
    let mode = |p: &str| fs::metadata(dir.0.join(p)).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode("Trash/files"), 0o700);
    assert_eq!(mode("Trash/info"), 0o700);
    assert_eq!(mode("Trash/info/my file%.txt.trashinfo"), 0o600);
    // A second file with the same name gets a numbered slot.
    let second = dir.file("my file%.txt", 2);
    assert_eq!(
        trash.put(&second).unwrap(),
        dir.0.join("Trash/files/my file%.txt.1")
    );
    assert!(trash.put(&stored).is_err(), "already in the trash");
    assert!(trash.put(Path::new("/")).is_err());
}
