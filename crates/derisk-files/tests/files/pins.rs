//! The folders pinned to the sidebar.

use std::{
    fs,
    path::{Path, PathBuf},
};

use derisk_files::{Browser, FilesApp, Pins, fs_ops::Percent};

use super::TempDir;

#[test]
fn a_folder_is_pinned_and_taken_off() {
    let dir = TempDir::new("pin");
    let file = dir.0.join("gtk-3.0/bookmarks");
    let folder = Path::new("/home/me/Školské úlohy 100%");
    let mut pins = Pins::at(file.clone());
    assert_eq!(pins.folders().count(), 0);

    pins.toggle(folder).unwrap();
    assert!(pins.hold(folder));
    let again = Pins::at(file.clone());
    let pinned: Vec<_> = again.folders().collect();
    assert_eq!(
        pinned,
        [("Školské úlohy 100%".to_owned(), folder.to_owned())]
    );

    pins.toggle(folder).unwrap();
    assert!(!pins.hold(folder));
    assert_eq!(fs::read_to_string(file).unwrap(), "");
}

#[test]
fn other_bookmarks_stay_as_they_are() {
    let dir = TempDir::new("pins");
    let file = dir.0.join("bookmarks");
    fs::write(&file, "sftp://server/films Films\n").unwrap();
    let mut pins = Pins::at(file.clone());
    // Another app writes one after these were read.
    let now = "sftp://server/films Films\nfile:///srv/my%20work Work\n";
    fs::write(&file, now).unwrap();

    pins.toggle(Path::new("/srv/notes")).unwrap();
    let names: Vec<_> = pins.folders().map(|(name, _)| name).collect();
    assert_eq!(names, ["Work", "notes"]);
    let text = fs::read_to_string(file).unwrap();
    assert_eq!(text, format!("{now}file:///srv/notes\n"));
}

#[test]
fn a_wrong_address_is_no_path() {
    assert_eq!(Percent::decode("/a%2"), None);
    assert_eq!(Percent::decode("/a%zz"), None);
    assert_eq!(
        Percent::decode("/a%20b").as_deref(),
        Some(Path::new("/a b"))
    );
}

#[test]
fn a_place_is_not_pinned() {
    let dir = TempDir::new("pinnable");
    let mut app = FilesApp::new(Browser::new(dir.0.clone()), Box::new(|_| Ok(())));
    app.pins = Pins::at(dir.0.join("bookmarks"));
    assert_eq!(app.pinnable(), Some(dir.0.as_path()));
    app.toggle_pin();
    assert!(app.pins.hold(&dir.0));
    assert!(!app.look_for_pins());

    app.go(|browser| browser.navigate(PathBuf::from("/")));
    assert_eq!(app.pinnable(), None);
    app.toggle_pin();
    assert_eq!(app.pins.folders().count(), 1);
}
