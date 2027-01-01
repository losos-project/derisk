use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf};

use derisk_editor::{Asking, Document, EditorApp, MAX_FILE_SIZE};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("derisk-editor-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn refuses_binary_and_huge_files() {
    let dir = temp_dir("refuse");
    fs::write(dir.join("binary"), [0xff, 0xfe, 0x00]).unwrap();
    assert!(Document::open(&dir.join("binary")).is_err());
    let big = fs::File::create(dir.join("big")).unwrap();
    big.set_len(MAX_FILE_SIZE + 1).unwrap();
    assert!(Document::open(&dir.join("big")).is_err());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn saving_keeps_permissions_and_clears_dirty() {
    let dir = temp_dir("save");
    let path = dir.join("script.sh");
    fs::write(&path, "echo hi\n").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    let mut doc = Document::open(&path).unwrap();
    assert_eq!(doc.name(), "script.sh");
    assert!(!doc.is_dirty());
    doc.text.push_str("echo bye\n");
    assert!(doc.is_dirty());
    doc.save().unwrap();
    assert!(!doc.is_dirty());
    assert_eq!(fs::read_to_string(&path).unwrap(), "echo hi\necho bye\n");
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o755
    );
    assert!(Document::default().save().is_err(), "untitled needs a path");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn saving_never_writes_through_a_planted_name() {
    // Another user who can write to the directory used to be able to plant
    // `<file>.derisk-save` as a symlink, and the save wrote the document
    // through it into whatever it pointed at.
    let dir = temp_dir("planted");
    let victim = dir.join("bashrc");
    fs::write(&victim, "untouched\n").unwrap();
    let path = dir.join("notes.txt");
    fs::write(&path, "shared\n").unwrap();
    std::os::unix::fs::symlink(&victim, dir.join("notes.txt.derisk-save")).unwrap();
    let mut doc = Document::open(&path).unwrap();
    doc.text.push_str("more\n");
    doc.save().unwrap();
    assert_eq!(fs::read_to_string(&victim).unwrap(), "untouched\n");
    assert_eq!(fs::read_to_string(&path).unwrap(), "shared\nmore\n");
    assert!(
        !fs::symlink_metadata(&path)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    // Nothing left behind but the planted link.
    let left: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    assert_eq!(left.len(), 3, "{left:?}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn finds_replaces_and_reports_positions() {
    let mut doc = Document::default();
    doc.text = "Alpha beta\nALPHA gamma\nalpha".into();
    assert_eq!(doc.find("alpha"), [0, 11, 23]);
    assert_eq!(doc.find("").len(), 0);
    assert_eq!(doc.replace_all("alpha", "omega"), 1);
    assert_eq!(doc.replace_all("", "x"), 0);
    assert!(doc.text.ends_with("omega"));
    assert_eq!(doc.line_column(0), (1, 1));
    assert_eq!(doc.line_column(13), (2, 3));
    // Lowercasing İ changes its byte length; fall back to exact case.
    let mut turkish = Document::default();
    turkish.text = "İstanbul istanbul".into();
    assert_eq!(turkish.find("istanbul"), [10]);
}

#[test]
fn a_file_that_is_not_there_is_made_by_the_first_save() {
    let dir = temp_dir("new");
    let path = dir.join("new.txt");
    let mut app = EditorApp::open(&path);
    assert!(app.status().unwrap().starts_with("New file"));
    assert!(app.can_save(), "even while it is empty");
    app.document.text = "draft".into();
    app.save();
    assert_eq!(fs::read_to_string(&path).unwrap(), "draft");
    assert!(!app.can_save());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_document_without_a_file_asks_where_to_save() {
    let dir = temp_dir("target");
    let path = dir.join("notes.txt");
    let mut app = EditorApp::new();
    app.document.text = "draft".into();
    app.save();
    assert_eq!(app.asking, Some(Asking::Target));
    app.target = "notes.txt".into();
    app.save_as();
    let error = app.error().unwrap();
    assert_eq!(error.to_string(), "Could not save");
    assert_eq!(error.doc().unwrap().page(), "troubleshooting");
    assert_eq!(app.asking, Some(Asking::Target), "to try another");
    app.target = path.display().to_string();
    app.save_as();
    assert!(app.error().is_none() && app.asking.is_none());
    assert_eq!(fs::read_to_string(&path).unwrap(), "draft");
    assert_eq!(app.location, path.display().to_string());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_box_opens_a_path_and_finds_anything_else() {
    let dir = temp_dir("box");
    let (one, two) = (dir.join("one.txt"), dir.join("two.txt"));
    fs::write(&one, "tea and tea").unwrap();
    fs::write(&two, "coffee").unwrap();
    let mut app = EditorApp::open(&one);
    assert_eq!(app.location, one.display().to_string());
    assert_eq!(app.matches(), None);
    app.typed("tea");
    assert_eq!(app.matches(), Some(2));
    app.go_to_typed();
    assert_eq!(app.document.path(), Some(one.as_path()));
    app.typed(&two.display().to_string());
    assert_eq!(app.matches(), None, "a path is not looked for");
    app.go_to_typed();
    assert_eq!(app.document.text, "coffee");
    app.typed("tea");
    app.stop_finding();
    assert_eq!(app.location, two.display().to_string());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn opening_another_file_asks_before_changes_are_lost() {
    let dir = temp_dir("discard");
    let path = dir.join("one.txt");
    fs::write(&path, "one").unwrap();
    let mut app = EditorApp::new();
    app.document.text = "draft".into();
    app.typed(&path.display().to_string());
    app.go_to_typed();
    assert_eq!(app.document.text, "draft");
    let pending = app.confirm_discard.clone().unwrap();
    app.request(pending);
    assert_eq!(app.document.text, "one");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn replacing_says_in_how_many_places() {
    let mut app = EditorApp::new();
    app.document.text = "tea, tea".into();
    app.typed("tea");
    app.replace = "coffee".into();
    app.ask(Asking::Replacement);
    app.replace_all();
    assert_eq!(app.document.text, "coffee, coffee");
    assert_eq!(app.status(), Some("Replaced in 2 places"));
    assert_eq!(app.asking, None);
}
