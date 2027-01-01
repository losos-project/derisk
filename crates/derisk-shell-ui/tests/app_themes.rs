//! The themes of GTK, libadwaita and Kvantum in the person's folders.

use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

use derisk_shell_ui::theme::{AppThemes, app_theme_argv};
use mcsapi_theme::Theme;

/// The home folder of a test, gone at its end.
struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("derisk-{name}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn themes(&self) -> AppThemes {
        AppThemes::new(&self.0, self.0.join(".config"), Vec::new())
    }

    fn read(&self, path: impl AsRef<Path>) -> String {
        fs::read_to_string(self.0.join(path)).unwrap()
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn another_theme_takes_the_place_of_the_last() {
    let home = Home::new("themes");
    let dark = home.themes().publish(&Theme::dark(), None).unwrap();
    let light = home
        .themes()
        .publish(&Theme::light(), Some(&Theme::dark()))
        .unwrap();
    assert_ne!(dark, light);
    let folder = home.0.join(".themes");
    assert!(!folder.join(&dark).exists());
    for file in ["gtk-3.0/gtk.css", "gtk-4.0/gtk.css"] {
        assert!(folder.join(&light).join(file).is_file());
    }
    let choice = home.read(".config/Kvantum/kvantum.kvconfig");
    assert!(choice.contains(&format!("theme={light}\n")));
    let css = home.read(".config/gtk-4.0/gtk.css");
    assert!(css.contains("prefers-color-scheme: light"));
    assert!(css.contains("prefers-color-scheme: dark"));
}

#[test]
fn files_of_the_person_stay() {
    let home = Home::new("own");
    let config = home.0.join(".config");
    fs::create_dir_all(config.join("Kvantum")).unwrap();
    fs::create_dir_all(config.join("gtk-4.0")).unwrap();
    fs::write(config.join("Kvantum/kvantum.kvconfig"), "theme=Mine\n").unwrap();
    // A link to a file that is not there now, as on a drive that is away.
    let link = config.join("gtk-4.0/gtk.css");
    std::os::unix::fs::symlink("/nowhere/gtk.css", &link).unwrap();
    home.themes().publish(&Theme::dark(), None).unwrap();
    assert_eq!(
        home.read(".config/Kvantum/kvantum.kvconfig"),
        "theme=Mine\n"
    );
    assert_eq!(fs::read_link(link).unwrap(), Path::new("/nowhere/gtk.css"));
}

#[test]
fn a_qt_style_of_the_person_stays() {
    assert_eq!(AppThemes::qt_style(None), Some("kvantum"));
    let own = OsStr::new("kvantum");
    assert_eq!(AppThemes::qt_style(Some(own)), Some("kvantum"));
    assert_eq!(AppThemes::qt_style(Some(OsStr::new("fusion"))), None);
}

#[test]
fn apps_hear_of_the_theme_the_scheme_and_the_fonts() {
    let commands: Vec<String> = app_theme_argv(&Theme::light(), "derisk-1", Some("kvantum"))
        .map(|argv| argv.join(" "))
        .collect();
    let interface = "dconf write /org/gnome/desktop/interface";
    assert_eq!(
        commands,
        [
            format!("{interface}/gtk-theme 'derisk-1'"),
            format!("{interface}/color-scheme 'prefer-light'"),
            format!("{interface}/font-name 'Slop Sans 10.5'"),
            format!("{interface}/monospace-font-name 'Hack 9'"),
            "dbus-update-activation-environment --systemd QT_STYLE_OVERRIDE=kvantum".to_owned(),
        ]
    );
    let commands = app_theme_argv(&Theme::dark(), "derisk-1", None);
    assert_eq!(commands.count(), 4);
}
