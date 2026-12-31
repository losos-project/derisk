//! The box over the listing: a path to go to, or a filter.

use std::path::{Path, PathBuf};

use derisk_files::{Browser, FilesApp};

/// Files on a folder with two files and a folder in it.
fn files(name: &str) -> (FilesApp, PathBuf) {
    let dir = std::env::temp_dir().join(format!("derisk-location-{name}-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("Work")).unwrap();
    for file in ["Notes.md", "Report.docx"] {
        std::fs::write(dir.join(file), "x").unwrap();
    }
    let dir = dir.canonicalize().unwrap();
    let app = FilesApp::new(Browser::new(&dir), Box::new(|_| Ok(())));
    (app, dir)
}

fn shown(app: &FilesApp) -> Vec<&str> {
    let browser = app.browser.as_ref().unwrap();
    browser.visible().map(|entry| entry.name.as_str()).collect()
}

fn cwd(app: &FilesApp) -> &Path {
    app.browser.as_ref().unwrap().cwd()
}

#[test]
fn a_word_filters_and_a_path_does_not() {
    let (mut app, dir) = files("filter");
    assert_eq!(app.location, dir.display().to_string());
    app.typed("note");
    assert_eq!(shown(&app), ["Notes.md"]);
    app.go_to_typed();
    assert_eq!(cwd(&app), dir, "a filter goes nowhere");
    app.typed("/no");
    assert_eq!(shown(&app), ["Work", "Notes.md", "Report.docx"]);
    app.typed("report");
    app.stop_filtering();
    assert_eq!(app.location, dir.display().to_string());
    assert_eq!(shown(&app).len(), 3);
}

#[test]
fn enter_goes_to_a_path() {
    let (mut app, dir) = files("path");
    let work = dir.join("Work");
    app.typed(&work.display().to_string());
    app.go_to_typed();
    assert_eq!(cwd(&app), work);
    app.typed("~");
    app.go_to_typed();
    let home = PathBuf::from(std::env::var_os("HOME").unwrap());
    assert_eq!(cwd(&app), home.canonicalize().unwrap());
}

#[test]
fn the_filter_stays_in_the_box_until_another_folder_opens() {
    let (mut app, dir) = files("stays");
    app.typed("work");
    app.go(Browser::refresh);
    assert_eq!(app.location, "work");
    app.activate(&dir.join("Work"));
    assert_eq!(app.location, dir.join("Work").display().to_string());
}
