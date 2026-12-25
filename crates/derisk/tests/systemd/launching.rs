//! Commands that start apps and restart units.

use derisk::{action::Effect, systemd};

#[test]
fn apps_launch_as_transient_units_in_the_app_slice() {
    let argv = systemd::launch_argv("org.gnome.Nautilus.desktop", 7).unwrap();
    assert_eq!(&argv[..2], ["systemd-run", "--user"]);
    assert!(argv.contains(&"--slice=app-graphical.slice".to_owned()));
    let unit = argv.iter().find_map(|a| a.strip_prefix("--unit=")).unwrap();
    assert!(unit.starts_with("app-derisk-org.gnome.Nautilus@"));
    assert!(unit.ends_with(".service"));
    assert_eq!(argv.last().unwrap(), "org.gnome.Nautilus");
    assert_eq!(argv[argv.len() - 2], "--");
}

#[test]
fn a_new_desktop_never_names_a_unit_the_last_one_left_running() {
    // The count starts again at 1 with every desktop; the process ID is
    // what keeps the first launch of this one apart from the last one's.
    let first = systemd::app_unit("org.derisk.terminal.desktop", systemd::instance(1));
    assert_ne!(first, systemd::app_unit("org.derisk.terminal.desktop", 1));
    assert_ne!(
        first,
        systemd::app_unit("org.derisk.terminal.desktop", systemd::instance(2))
    );
    assert_eq!(systemd::instance(1) >> 20, u64::from(std::process::id()));
}

#[test]
fn only_plain_command_names_are_launchable() {
    for ok in ["firefox", "org.kde.dolphin.desktop", "gtk4-demo", "g++"] {
        assert!(systemd::is_launchable(ok), "{ok}");
        assert!(systemd::launch_argv(ok, 1).is_some());
    }
    for bad in [
        "",
        "/usr/bin/x",
        "../x",
        ".hidden",
        "-rf",
        "a b",
        "a;b",
        "$(x)",
        "é",
    ] {
        assert!(!systemd::is_launchable(bad), "{bad}");
        assert!(systemd::launch_argv(bad, 1).is_none());
    }
}

#[test]
fn escape_follows_systemd_escape() {
    assert_eq!(systemd::escape("foo-bar"), "foo\\x2dbar");
    assert_eq!(systemd::escape("a b"), "a\\x20b");
    assert_eq!(systemd::escape("x.y_z"), "x.y_z");
}

#[test]
fn effects_map_to_systemd_commands() {
    let restart = systemd::effect_argv(
        &Effect::RestartUnit {
            unit: "x.service".into(),
        },
        0,
        None,
    );
    assert_eq!(
        restart.unwrap(),
        [
            "systemctl",
            "--user",
            "restart",
            "--no-block",
            "--",
            "x.service"
        ]
    );
    assert!(systemd::effect_argv(&Effect::Close { window: 1 }, 0, None).is_none());
}
