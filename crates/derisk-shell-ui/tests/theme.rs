//! The theme's published files, and what apps and the user manager are told.

use std::{fs, path::Path};

use derisk_shell_ui::theme::{
    QT_ICON_THEME, cursor_theme_argv, environment, icon_theme_argv, publish,
};
use mcsapi_theme::Theme;

#[test]
fn publish_replaces_every_file() {
    let dir = std::env::temp_dir().join(format!("derisk-theme-{}", std::process::id()));
    publish(&dir, "derisk-dark", &Theme::dark(), None).unwrap();
    publish(&dir, "derisk-light", &Theme::light(), Some("derisk-1")).unwrap();
    let json = fs::read_to_string(dir.join("theme.json")).unwrap();
    assert!(json.contains("\"id\":\"derisk-light\""));
    let ini = fs::read_to_string(dir.join("config/gtk-4.0/settings.ini")).unwrap();
    assert!(ini.contains("gtk-application-prefer-dark-theme=0"));
    assert!(ini.ends_with("\ngtk-theme-name=derisk-1\n"));
    let xml = fs::read_to_string(dir.join("android/values/colors.xml")).unwrap();
    assert!(xml.contains("mcsapi_primary"));
    // No temporary files are left behind.
    assert!(!dir.join("theme.json.tmp").exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn environment_puts_the_gtk_settings_first_once() {
    let dir = Path::new("/run/user/1000/derisk");
    let env = environment(
        dir,
        &Theme::dark(),
        Some("/run/user/1000/derisk/config:/etc/xdg".into()),
    );
    let dirs = env.iter().find(|(k, _)| k == "XDG_CONFIG_DIRS").unwrap();
    assert_eq!(dirs.1, "/run/user/1000/derisk/config:/etc/xdg");
    let env = environment(dir, &Theme::dark(), None);
    assert!(env.contains(&(
        "XDG_CONFIG_DIRS".into(),
        "/run/user/1000/derisk/config:/etc/xdg".into()
    )));
    assert!(env.contains(&("XCURSOR_SIZE".into(), "24".into())));
    // Phinger is the default, the light cursors on the dark theme.
    assert!(env.contains(&("XCURSOR_THEME".into(), "phinger-cursors-light".into())));
    assert!(env.contains(&(QT_ICON_THEME.into(), Theme::dark().icons.theme)));
}

#[test]
fn cursor_theme_argv_writes_gsettings_and_the_activation_environment() {
    let argv: Vec<_> = cursor_theme_argv("phinger-cursors-light").collect();
    assert_eq!(
        argv[0],
        [
            "dconf",
            "write",
            "/org/gnome/desktop/interface/cursor-theme",
            "'phinger-cursors-light'"
        ]
    );
    assert_eq!(
        argv[1],
        [
            "dbus-update-activation-environment",
            "--systemd",
            "XCURSOR_THEME=phinger-cursors-light"
        ]
    );
    assert_eq!(
        cursor_theme_argv(r"It's\Odd").next().unwrap()[3],
        r"'It\'s\\Odd'"
    );
    assert!(cursor_theme_argv("").next().is_none());
    assert!(cursor_theme_argv("Bad\nName").next().is_none());
}

#[test]
fn icon_theme_argv_quotes_the_name_for_dconf() {
    let argv: Vec<_> = icon_theme_argv("Papirus-Dark").collect();
    assert_eq!(
        argv[0],
        [
            "dconf",
            "write",
            "/org/gnome/desktop/interface/icon-theme",
            "'Papirus-Dark'"
        ]
    );
    assert_eq!(
        argv[1],
        [
            "dbus-update-activation-environment",
            "--systemd",
            "QT_QPA_SYSTEM_ICON_THEME=Papirus-Dark"
        ]
    );
    assert_eq!(
        icon_theme_argv(r"It's\Odd").next().unwrap()[3],
        r"'It\'s\\Odd'"
    );
    assert!(icon_theme_argv("").next().is_none());
    assert!(icon_theme_argv("Bad\nName").next().is_none());
}
