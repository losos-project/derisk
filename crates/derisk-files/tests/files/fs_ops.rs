//! The file operations under the browser: listing, names, copies and moves.

use std::{
    ffi::OsStr,
    fs,
    path::Path,
    time::{Duration, UNIX_EPOCH},
};

use derisk_files::fs_ops::{
    copy_recursive, human_size, move_path, timestamp, unused_path, validate_name,
};

use super::TempDir;

#[test]
fn names_are_validated() {
    assert!(validate_name("report.pdf").is_ok());
    for bad in ["", ".", "..", "a/b", "nul\0"] {
        assert!(validate_name(bad).is_err(), "{bad:?}");
    }
    assert!(validate_name(&"a".repeat(256)).is_err());
}

#[test]
fn unused_paths_add_copy_before_the_extension() {
    let dir = TempDir::new("unused");
    assert_eq!(
        unused_path(&dir.0, OsStr::new("a.txt")),
        dir.0.join("a.txt")
    );
    dir.file("a.txt", 1);
    assert_eq!(
        unused_path(&dir.0, OsStr::new("a.txt")),
        dir.0.join("a (copy).txt")
    );
    dir.file("a (copy).txt", 1);
    assert_eq!(
        unused_path(&dir.0, OsStr::new("a.txt")),
        dir.0.join("a (copy 2).txt")
    );
    dir.file(".bashrc", 1);
    assert_eq!(
        unused_path(&dir.0, OsStr::new(".bashrc")),
        dir.0.join(".bashrc (copy)")
    );
}

#[test]
fn copies_trees_and_keeps_links() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new("copy");
    dir.file("src/a.txt", 3);
    dir.file("src/sub/b.txt", 5);
    std::os::unix::fs::symlink("a.txt", dir.0.join("src/link")).unwrap();
    copy_recursive(&dir.0.join("src"), &dir.0.join("dst")).unwrap();
    assert_eq!(fs::read(dir.0.join("dst/sub/b.txt")).unwrap().len(), 5);
    assert_eq!(
        fs::read_link(dir.0.join("dst/link")).unwrap(),
        Path::new("a.txt")
    );
    // Modes come across, a private folder stays private, and an existing
    // name (or a link planted at it) is never written through.
    let mode = |p: &str| {
        fs::symlink_metadata(dir.0.join(p))
            .unwrap()
            .permissions()
            .mode()
            & 0o777
    };
    fs::set_permissions(dir.0.join("src/sub"), fs::Permissions::from_mode(0o700)).unwrap();
    fs::set_permissions(dir.0.join("src/a.txt"), fs::Permissions::from_mode(0o640)).unwrap();
    copy_recursive(&dir.0.join("src"), &dir.0.join("dst2")).unwrap();
    assert_eq!(mode("dst2/sub"), 0o700);
    assert_eq!(mode("dst2/a.txt"), 0o640);
    std::os::unix::fs::symlink(dir.0.join("victim"), dir.0.join("planted")).unwrap();
    assert!(copy_recursive(&dir.0.join("src/a.txt"), &dir.0.join("planted")).is_err());
    assert!(!dir.0.join("victim").exists());
    assert!(copy_recursive(&dir.0.join("src"), &dir.0.join("src/sub/inner")).is_err());
    assert!(move_path(&dir.0.join("src"), &dir.0.join("src/sub/inner")).is_err());
    assert!(move_path(&dir.0.join("src/a.txt"), &dir.0.join("dst/sub/b.txt")).is_err());
    move_path(&dir.0.join("src"), &dir.0.join("moved")).unwrap();
    assert!(!dir.0.join("src").exists());
    assert!(dir.0.join("moved/sub/b.txt").exists());
}

#[test]
fn formats_sizes_and_times() {
    assert_eq!(human_size(0), "0 B");
    assert_eq!(human_size(1023), "1023 B");
    assert_eq!(human_size(1536), "1.5 KiB");
    assert_eq!(human_size(5 * 1024 * 1024 * 1024), "5.0 GiB");
    assert_eq!(timestamp(UNIX_EPOCH), "1970-01-01T00:00:00");
    let leap = UNIX_EPOCH + Duration::from_secs(951_782_400 + 3661);
    assert_eq!(timestamp(leap), "2000-02-29T01:01:01");
}
