//! The name and icon that an installed app brings itself.

#![cfg(not(target_arch = "wasm32"))]

use std::fs;

use derisk_store::flatpak::{Flatpak, Local};

#[test]
fn an_app_is_called_as_in_the_menu() {
    let exports = std::env::temp_dir().join(format!("derisk-exports-{}", std::process::id()));
    let icons = exports.join("icons/hicolor/scalable/apps");
    fs::create_dir_all(&icons).unwrap();
    fs::create_dir_all(exports.join("applications")).unwrap();
    let entry = "[Desktop Entry]\nType=Application\nName=Files\nComment=Browse files\n\
                 Icon=org.example.files\nExec=flatpak run org.example.files\n";
    fs::write(
        exports.join("applications/org.example.files.desktop"),
        entry,
    )
    .unwrap();
    let icon = icons.join("org.example.files.svg");
    fs::write(&icon, "<svg/>").unwrap();

    let there = exports.to_str().unwrap();
    let local = Local::default();
    let menu = local.exported(there, "org.example.files").unwrap();
    assert_eq!(menu.name, "Files");
    assert_eq!(menu.summary, "Browse files");
    assert_eq!(menu.icon.as_deref(), icon.to_str());
    assert_eq!(local.exported(there, "org.example.other"), None);
    fs::remove_dir_all(exports).unwrap();
}
