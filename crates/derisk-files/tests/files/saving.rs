//! Files as the picker of where to save.

use derisk_file_choice::{Request, What};

use super::{
    TempDir,
    picking::{asks, listed, picker, uri, uris},
};

#[test]
fn saving_asks_before_it_replaces_and_refuses_what_is_no_name() {
    let dir = TempDir::new("pick-save");
    let old = dir.file("old.txt", 1);
    dir.file("sub/x", 1);
    let request = Request {
        name: "new.txt".into(),
        ..asks(What::Save)
    };
    let mut app = picker(&dir, request);
    assert_eq!(uris(app.accept()), [uri(&dir.0.join("new.txt"))]);
    app.press(&old, false);
    assert_eq!(app.accept(), None);
    assert_eq!(app.picking.as_ref().unwrap().replacing, Some(old.clone()));
    assert_eq!(uris(app.replace()), [uri(&old)]);

    let mut save = |name: &str| {
        name.clone_into(&mut app.picking.as_mut().unwrap().name);
        let answer = app.accept().map(|answer| answer.uris);
        (answer, app.error.is_some())
    };
    assert_eq!(save(""), (None, false));
    assert_eq!(save("a/b"), (None, true));
    assert_eq!(save("/no/such/folder"), (None, true));
    let typed = dir.0.join("sub/y");
    let typed = typed.to_str().unwrap();
    assert_eq!(save(typed), (Some(vec![format!("file://{typed}")]), false));
    assert_eq!(save("sub"), (None, false));
    assert_eq!(listed(&app), ["x"], "the name of a folder opens it");
}
