//! Which programs the browser choice screen lists.

use derisk_settings_model::choice::{FLATHUB_BROWSERS, browsers, parse_browser};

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
fn installed_browsers_replace_their_flathub_entries() {
    let dir = std::env::temp_dir().join(format!("derisk-choice-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("org.mozilla.firefox.desktop"),
        "[Desktop Entry]\nType=Application\nName=Firefox\nMimeType=x-scheme-handler/https;\n",
    )
    .unwrap();
    let list = browsers(std::slice::from_ref(&dir));
    fs::remove_dir_all(&dir).unwrap();
    let firefox: Vec<_> = list
        .iter()
        .filter(|b| b.id == "org.mozilla.firefox.desktop")
        .collect();
    assert_eq!(firefox.len(), 1);
    assert!(firefox[0].installed());
    assert_eq!(list.len(), FLATHUB_BROWSERS.len());
    assert!(
        list.iter()
            .filter(|b| !b.installed())
            .all(|b| b.flathub.is_some())
    );
}
