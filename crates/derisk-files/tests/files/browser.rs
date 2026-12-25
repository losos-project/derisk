//! Browsing: history, sorting, the selection, edits and the clipboard.

use std::fs;

use derisk_files::{ClipboardOp, Kind, SortKey};

use super::{TempDir, browser, names};

#[test]
fn lists_folders_first_and_hides_dot_files() {
    let dir = TempDir::new("list");
    dir.file("b.txt", 10);
    dir.file("A.txt", 30);
    dir.file(".hidden", 1);
    fs::create_dir(dir.0.join("zeta")).unwrap();
    let mut files = browser(&dir);
    assert_eq!(names(&files), ["zeta", "A.txt", "b.txt"]);
    files.show_hidden = true;
    assert_eq!(names(&files), ["zeta", ".hidden", "A.txt", "b.txt"]);
    files.show_hidden = false;
    files.sort_by(SortKey::Size);
    assert_eq!(names(&files), ["zeta", "b.txt", "A.txt"]);
    files.sort_by(SortKey::Size);
    assert_eq!(files.sort(), (SortKey::Size, true));
    assert_eq!(names(&files), ["zeta", "A.txt", "b.txt"]);
    files.filter = "B.T".into();
    assert_eq!(names(&files), ["b.txt"]);
    let entry = files.visible().next().unwrap();
    assert_eq!((entry.kind, entry.size), (Kind::File, 10));
}

#[test]
fn history_moves_back_forward_and_up() {
    let dir = TempDir::new("history");
    fs::create_dir_all(dir.0.join("a/b")).unwrap();
    let mut files = browser(&dir);
    files.navigate(dir.0.join("a")).unwrap();
    files.navigate(dir.0.join("a/b")).unwrap();
    files.go_back().unwrap();
    assert_eq!(files.cwd(), dir.0.join("a"));
    assert!(files.can_go_forward());
    files.go_forward().unwrap();
    assert_eq!(files.cwd(), dir.0.join("a/b"));
    files.go_up().unwrap();
    assert_eq!(files.cwd(), dir.0.join("a"));
    assert!(!files.can_go_forward(), "navigating clears forward history");
    assert!(files.navigate(dir.0.join("missing")).is_err());
    assert_eq!(
        files.cwd(),
        dir.0.join("a"),
        "failed navigation changes nothing"
    );
    files.go_back().unwrap();
    files.go_back().unwrap();
    files.go_back().unwrap();
    assert_eq!(files.cwd(), dir.0);
    assert!(!files.can_go_back());
}

#[test]
fn creates_renames_and_trashes() {
    let dir = TempDir::new("edit");
    let mut files = browser(&dir);
    let folder = files.create_folder("Projects").unwrap();
    assert!(folder.is_dir());
    assert!(files.create_folder("Projects").is_err());
    assert!(files.create_file("../escape").is_err());
    let note = files.create_file("note.txt").unwrap();
    dir.file("taken.txt", 1);
    assert!(
        files.rename(&note, "taken.txt").is_err(),
        "never overwrites"
    );
    let renamed = files.rename(&note, "renamed.txt").unwrap();
    assert!(files.is_selected(&renamed));
    files.select(&folder, true);
    assert_eq!(files.selection().len(), 2);
    assert_eq!(files.trash_selection().unwrap(), 2);
    assert_eq!(names(&files), ["taken.txt"]);
    assert!(dir.0.join(".Trash/files/Projects").is_dir());
    assert!(files.selection().is_empty());
}

#[test]
fn copy_and_cut_paste() {
    let dir = TempDir::new("paste");
    fs::create_dir(dir.0.join("dest")).unwrap();
    let a = dir.file("a.txt", 4);
    let mut files = browser(&dir);
    files.select(&a, false);
    files.set_clipboard(ClipboardOp::Copy);
    assert_eq!(files.paste().unwrap(), [dir.0.join("a (copy).txt")]);
    assert_eq!(
        files.clipboard().unwrap().0,
        ClipboardOp::Copy,
        "copies can repeat"
    );

    files.select(&a, false);
    files.set_clipboard(ClipboardOp::Cut);
    assert_eq!(
        files.paste().unwrap(),
        std::slice::from_ref(&a),
        "cut into the same folder stays"
    );
    files.navigate(dir.0.join("dest")).unwrap();
    assert_eq!(files.paste().unwrap(), [dir.0.join("dest/a.txt")]);
    assert!(!a.exists());
    assert!(files.clipboard().is_none(), "cut clipboard empties");
    files.select_all();
    assert_eq!(files.selection().len(), 1);
    files.clear_selection();
    assert!(files.selection().is_empty());
}
