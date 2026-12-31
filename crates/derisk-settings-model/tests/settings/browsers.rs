//! Which programs the browser choice screen lists.

use std::sync::Arc;

use derisk_flatpak::Remote;
use derisk_settings_model::choice::{Browser, browsers, parse_browser};
use derisk_sys::fs;

#[test]
fn only_visible_https_handlers_are_browsers() {
    let firefox = "[Desktop Entry]\nType=Application\nName=Firefox\nIcon=firefox\n\
                   MimeType=text/html;x-scheme-handler/http;x-scheme-handler/https;\n\
                   [Desktop Action new-window]\nName=New Window\n";
    assert_eq!(
        parse_browser(firefox),
        Some(("Firefox".into(), "firefox".into()))
    );
    assert_eq!(
        parse_browser(&firefox.replace("Icon", "NoDisplay=true\nIcon")),
        None
    );
    assert_eq!(
        parse_browser(&firefox.replace("x-scheme-handler/https;", "")),
        None
    );
    assert_eq!(
        parse_browser("[Desktop Entry]\nType=Application\nName=Files\n"),
        None
    );
}

#[test]
fn installed_browsers_can_be_chosen_right_away() {
    let dir = std::env::temp_dir().join(format!("derisk-choice-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("org.mozilla.firefox.desktop"),
        "[Desktop Entry]\nType=Application\nName=Firefox\nMimeType=x-scheme-handler/https;\n",
    )
    .unwrap();
    let list = browsers(&[dir.clone(), dir.clone()]);
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, "org.mozilla.firefox.desktop");
    assert!(list[0].installed());
}

#[test]
fn a_browser_is_offered_from_the_first_remote_that_has_it() {
    let remotes = "ours\tOurs\thttps://ours.example\tsystem\n\
                   other\t-\thttps://other.example\tsystem\n";
    let remotes: Vec<_> = Remote::parse(remotes).map(Arc::new).collect();
    let listed = "org.mozilla.firefox\tother\norg.gnome.Epiphany\tother\n\
                  org.gnome.Epiphany\tours\norg.example.App\tours\n";
    let from: Vec<_> = Browser::offered(&remotes, listed)
        .into_iter()
        .map(|browser| (browser.name, browser.remote.unwrap().title.clone()))
        .collect();
    let expected = [("Firefox", "other"), ("Web", "Ours")];
    assert_eq!(from, expected.map(|(a, b)| (a.to_owned(), b.to_owned())));
}
