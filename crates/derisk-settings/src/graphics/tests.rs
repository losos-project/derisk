use super::*;
use crate::flatpak::Context;

fn entry(id: &str, name: &str, exec: &str) -> DesktopEntry {
    let text = format!("[Desktop Entry]\nType=Application\nName={name}\nExec={exec}\n");
    DesktopEntry::parse(id, &text).unwrap()
}

fn maps() -> App {
    packed("org.example.Maps", "Maps")
}

fn packed(id: &str, name: &str) -> App {
    App {
        id: id.into(),
        name: name.into(),
        user: true,
        requested: Context::default(),
        overrides: Context::default(),
        bus_names: Vec::new(),
    }
}

#[test]
fn every_app_is_listed_once_and_a_systems_apps_as_that_system() {
    let installed = vec![
        entry("steam.desktop", "Steam", "steam %U"),
        entry(
            "android-com.example.desktop",
            "Phone app",
            "android-app-support run com.example",
        ),
        entry(
            "windows.notepad.desktop",
            "Notepad",
            "windows-app-support open notepad",
        ),
        entry(
            "org.derisk.files.desktop",
            "Files",
            "derisk launch org.derisk.files",
        ),
        entry(
            "org.example.Maps.desktop",
            "Maps",
            "flatpak run org.example.Maps",
        ),
        entry(
            "org.example.Maps.Trips.desktop",
            "Trips",
            "flatpak run org.example.Maps",
        ),
        entry("org.example.MapsPro.desktop", "Maps Pro", "maps-pro"),
    ];
    let desktop = packed("org.derisk.Shell", "Desktop");
    // The Flatpak Windows had before Compatibility.
    let windows = packed("org.derisk.windows", "Windows");
    let all = GraphicsApp::all(installed, &[maps(), desktop, windows], &[Guest::Windows]);
    let count = |name: &str| all.iter().filter(|app| app.name == name).count();
    for name in ["Steam", "Files", "Maps", "Maps Pro", "Windows"] {
        assert_eq!(count(name), 1, "{name}");
    }
    for name in ["Phone app", "Notepad", "Trips", "Desktop"] {
        assert_eq!(count(name), 0, "{name}");
    }
}

#[test]
fn a_flatpak_apps_choice_is_flatpaks_and_any_others_a_setting() {
    let mut settings = SettingsApp::open(None);
    settings.privacy.apps = Some(vec![maps()]);
    for id in ["org.example.Maps", "steam"] {
        assert!(settings.draws_with_card(id));
        settings.draw_with_card(id, false);
        assert!(!settings.draws_with_card(id));
    }
    assert_eq!(settings.settings.graphics.off, ["steam"]);
    settings.draw_with_card("org.example.Maps", true);
    assert!(settings.privacy.apps().unwrap()[0].overrides.is_empty());
}

#[test]
fn a_flatpak_of_derisks_own_has_the_setting_too() {
    let mut settings = SettingsApp::open(None);
    // Kept off before its Flatpak was there.
    settings.settings.graphics.allow("org.derisk.files", false);
    settings.privacy.apps = Some(vec![
        packed("org.derisk.files", "Files"),
        packed("org.derisk.windows", "Windows"),
    ]);
    assert!(!settings.draws_with_card("org.derisk.files"));
    settings.draw_with_card("org.derisk.files", true);
    assert!(settings.draws_with_card("org.derisk.files"));
    assert!(settings.settings.graphics.allows("org.derisk.files"));

    settings.draw_with_card("org.derisk.windows", false);
    assert_eq!(settings.settings.graphics.off, ["org.derisk.windows"]);
    assert!(!settings.privacy.apps().unwrap()[1].overrides.is_empty());
}
