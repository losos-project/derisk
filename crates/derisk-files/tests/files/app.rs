//! The app around the browser: what it opens, and what it says when it cannot.

use std::{cell::RefCell, fs, rc::Rc};

use derisk_files::{Browser, FilesApp};

use super::{TempDir, browser};

#[test]
fn app_opens_files_and_folders() {
    let dir = TempDir::new("app");
    let doc = dir.file("doc.txt", 1);
    fs::create_dir(dir.0.join("sub")).unwrap();
    let opened = Rc::new(RefCell::new(Vec::new()));
    let log = opened.clone();
    let mut app = FilesApp::new(
        Ok(browser(&dir)),
        Box::new(move |path| {
            log.borrow_mut().push(path.to_owned());
            Ok(())
        }),
    );
    app.activate(&doc);
    assert_eq!(*opened.borrow(), [doc]);
    app.activate(&dir.0.join("sub"));
    assert_eq!(app.browser.as_ref().unwrap().cwd(), dir.0.join("sub"));

    let missing = FilesApp::new(Browser::new(dir.0.join("nope")), Box::new(|_| Ok(())));
    assert!(
        missing
            .status()
            .unwrap()
            .starts_with("Could not open folder")
    );
    assert_eq!(
        missing.error().unwrap().doc().unwrap().heading(),
        Some("files-could-not-open-or-change-something")
    );
}
