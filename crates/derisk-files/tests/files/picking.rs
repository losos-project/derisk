//! Files as the file picker of other apps.

use std::path::Path;

use derisk_file_choice::{Answer, Choice, Filter, Request, Rule, What};
use derisk_files::{FilesApp, Picking, picking::LastFolder};
use derisk_icons::FileTypes;

use super::{TempDir, names};

/// The picker for `request` in `dir`, which knows a few types.
pub(super) fn picker(dir: &TempDir, request: Request) -> FilesApp {
    let types = dir.0.join(".types");
    let write = |file: &str, text: &str| {
        std::fs::create_dir_all(types.join("mime")).unwrap();
        std::fs::write(types.join("mime").join(file), text).unwrap();
    };
    write("globs2", "50:image/png:*.png\n50:text/markdown:*.md\n");
    write("subclasses", "text/markdown text/plain\n");
    let request = Request {
        folder: request.folder.or_else(|| Some(uri(&dir.0))),
        ..request
    };
    let last = LastFolder::at(dir.0.join(".state/picked-folder"));
    FilesApp::picker(Picking::new(
        request,
        FileTypes::read(&[types.join("mime")]),
        last,
    ))
}

pub(super) fn uri(path: &Path) -> String {
    format!("file://{}", path.display())
}

pub(super) fn asks(what: What) -> Request {
    Request {
        what,
        ..Request::default()
    }
}

pub(super) fn listed(app: &FilesApp) -> Vec<&str> {
    names(app.browser.as_ref().unwrap())
}

pub(super) fn uris(answer: Option<Answer>) -> Vec<String> {
    answer.unwrap().uris
}

#[test]
fn lists_folders_and_the_files_the_app_can_use() {
    let dir = TempDir::new("pick-filter");
    for name in ["a.PNG", "b.md", "c.bin", "sub/x"] {
        dir.file(name, 1);
    }
    std::fs::write(dir.0.join("d"), [0, 1]).unwrap();
    dir.file("README", 3);
    let filters = vec![
        Filter::new("By name", [Rule::Name("*.png".into())]),
        Filter::new("By type", [Rule::Type("image/*".into())]),
        Filter::new("Text", [Rule::Type("text/plain".into())]),
        Filter::new("All", [Rule::Name("*".into())]),
    ];
    let mut app = picker(
        &dir,
        Request {
            filters,
            filter: 1,
            ..asks(What::File)
        },
    );
    assert_eq!(listed(&app), ["sub", "a.PNG"]);
    app.choose_filter(0);
    assert_eq!(listed(&app), ["sub", "a.PNG"]);
    app.choose_filter(3);
    assert_eq!(
        listed(&app),
        ["sub", "a.PNG", "b.md", "c.bin", "d", "README"]
    );
    app.press(&dir.0.join("c.bin"), false);
    app.choose_filter(2);
    assert!(listed(&app).contains(&"b.md"), "markdown is text");
    assert!(listed(&app).contains(&"README"), "so is what reads as text");
    assert!(!listed(&app).contains(&"d"));
    app.press(&dir.0.join("b.md"), false);
    let answer = app.accept().unwrap();
    assert_eq!(answer.uris, [uri(&dir.0.join("b.md"))]);
    assert_eq!((answer.filter, answer.writable), (2, true));
}

#[test]
fn one_file_or_several_are_picked_and_a_folder_is_opened() {
    let dir = TempDir::new("pick-open");
    let (a, b) = (dir.file("a b", 1), dir.file("b", 1));
    let sub = dir.file("sub/c", 1);
    let mut app = picker(&dir, asks(What::File));
    assert!(!app.can_accept() && app.accept().is_none());
    app.press(&a, false);
    app.press(&b, true);
    assert_eq!(uris(app.accept()), [uri(&b)], "only one can be picked");
    app.press(sub.parent().unwrap(), false);
    assert_eq!(app.accept(), None);
    assert_eq!(listed(&app), ["c"]);

    let mut app = picker(&dir, asks(What::Files));
    app.press(&a, false);
    app.press(&b, true);
    app.picking.as_mut().unwrap().read_only = true;
    let answer = app.accept().unwrap();
    assert!(!answer.writable);
    assert_eq!(answer.uris, [uri(&a).replace(' ', "%20"), uri(&b)]);
}

#[test]
fn a_folder_is_the_open_one_unless_others_are_selected() {
    let dir = TempDir::new("pick-folder");
    let file = dir.file("one/file", 1);
    dir.file("two/file", 1);
    let (one, two) = (dir.0.join("one"), dir.0.join("two"));
    let mut app = picker(&dir, asks(What::Folders));
    assert_eq!(uris(app.accept()), [uri(&dir.0)]);
    app.press(&one, true);
    app.press(&two, true);
    assert_eq!(uris(app.accept()), [uri(&one), uri(&two)]);
    app.activate(&one);
    app.press(&file, false);
    assert_eq!(uris(app.accept()), [uri(&one)], "no file is picked");
}

#[test]
fn the_next_pick_starts_where_the_last_one_was_made() {
    let dir = TempDir::new("pick-last");
    let file = dir.file("näh/file", 1);
    let mut app = picker(&dir, asks(What::File));
    app.location = file.display().to_string();
    app.go_to_typed();
    assert_eq!(uris(app.accept()).len(), 1, "a typed file is selected");
    let gone = Request {
        folder: Some("file:///no/such/folder".into()),
        ..asks(What::File)
    };
    assert_eq!(listed(&picker(&dir, gone)), ["file"]);
}

#[test]
fn what_else_the_app_asks_is_answered() {
    let dir = TempDir::new("pick-choices");
    let choice = |id: &str, chosen: &str| Choice {
        id: id.into(),
        chosen: chosen.into(),
        ..Choice::default()
    };
    let mut app = picker(
        &dir,
        Request {
            choices: vec![choice("encoding", "utf8"), choice("links", "false")],
            ..asks(What::Folder)
        },
    );
    let picking = app.picking.as_mut().unwrap();
    assert_eq!(
        (picking.title(), picking.verb()),
        ("Choose a folder", "Choose")
    );
    picking.choose(1, "true");
    let answer = app.accept().unwrap();
    let chosen = [("encoding", "utf8"), ("links", "true")];
    assert_eq!(answer.choices, chosen.map(|(a, b)| (a.into(), b.into())));
}
