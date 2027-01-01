//! What an app ID a client made up may lead to.

use derisk_desktop::{apps::Apps, desktop::DesktopEntry};

/// Installed apps: one with an icon file of its own, one without an icon.
struct Installed;

impl Installed {
    fn apps() -> Apps {
        let entry = |id: &str, icon: &str| {
            let file = format!("[Desktop Entry]\nType=Application\nName=An app\nExec=run\n{icon}");
            DesktopEntry::parse(id, &file).unwrap()
        };
        let drawn = entry("org.example.Drawn.desktop", "Icon=/opt/drawn/icon.png\n");
        let plain = entry("plain.desktop", "");
        Apps::new([(&drawn, ""), (&plain, "")])
    }
}

#[test]
fn a_path_for_an_app_id_is_never_an_icon() {
    let apps = Installed::apps();
    for id in [
        "/home/me/secret.png",
        "/home/me/.plain",
        "/dev/zero",
        "../../secret",
        "icons/secret",
        "..",
    ] {
        assert_eq!(apps.look(id).icon, "", "{id}");
    }
}

#[test]
fn an_installed_apps_own_icon_may_be_a_path() {
    let apps = Installed::apps();
    assert_eq!(apps.look("org.example.Drawn").icon, "/opt/drawn/icon.png");
    assert_eq!(apps.look("plain").icon, "plain");
    assert_eq!(apps.look("org.example.other").icon, "org.example.other");
}

#[test]
fn an_app_is_opened_by_the_id_of_its_desktop_file() {
    let apps = Installed::apps();
    for id in ["org.example.Drawn", "org.example.drawn.desktop", "drawn"] {
        assert_eq!(apps.id(id), Some("org.example.Drawn.desktop"), "{id}");
    }
    assert_eq!(apps.id("org.example.other"), None);
}
