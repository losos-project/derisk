//! Starting apps, and the actions that wait for their windows.

use derisk_actions::action::{Action, Effect};
use derisk_desktop::{apps::Apps, desktop::DesktopEntry};
use derisk_geom::snap::SnapZone;
use derisk_shell::shell::{Error, Mode, WindowMachine};

use super::desktop;

#[test]
fn an_app_id_set_after_mapping_still_gets_queued_actions() {
    // GPUI maps its window before it sets the app ID.
    let mut shell = desktop();
    shell
        .run([
            Action::Launch {
                app: "org.derisk.calculator".into(),
            },
            Action::Snap {
                window: None,
                zone: SnapZone::Left,
            },
        ])
        .result
        .unwrap();
    let (w, _) = shell.map_window("app", "");
    assert_eq!(shell.mode(w), Some(Mode::Tiled));
    shell.set_app_id(w, "org.derisk.calculator").unwrap();
    assert_eq!(shell.window_label(w), Some(("org.derisk.calculator", "")));
    assert_eq!(
        shell.mode(w),
        Some(Mode::Snapped {
            zone: SnapZone::Left
        })
    );
}

#[test]
fn actions_after_a_launch_wait_for_the_new_window() {
    let mut shell = desktop();
    let effects = shell
        .run([
            Action::Launch {
                app: "kitty".into(),
            },
            Action::Snap {
                window: None,
                zone: SnapZone::Right,
            },
        ])
        .into_result()
        .unwrap();
    assert_eq!(
        effects,
        vec![Effect::Launch {
            app: "kitty".into()
        }]
    );
    let (w, _) = shell.map_window("kitty", "kitty");
    assert_eq!(
        shell.mode(w),
        Some(Mode::Snapped {
            zone: SnapZone::Right
        })
    );
}

#[test]
fn launch_rejects_paths_and_arguments() {
    let mut shell = desktop();
    for app in ["/bin/sh", "rm -rf", "-x", "a;b", ""] {
        assert_eq!(
            shell.apply(Action::Launch { app: app.into() }),
            Err(Error::NotLaunchable(app.into())),
            "{app}"
        );
    }
}

#[test]
fn a_machines_window_does_not_answer_a_launch_elsewhere() {
    let blue = || WindowMachine {
        name: "work".into(),
        label: derisk_machines::Label::Blue,
    };
    let zone = SnapZone::Maximize;
    let mut shell = desktop();
    // Not the machine's, then the host's, then the machine's once apps open
    // there.
    let maximized = [Some(false), None, Some(true)].map(|asked| {
        if asked.is_some() {
            let app = "foot".to_owned();
            let steps = [Action::Launch { app }, Action::Snap { window: None, zone }];
            shell.run(steps).into_result().unwrap();
        }
        let foot = shell.insert_window("foot", "Foot");
        if let Some(asked) = asked {
            shell.window_from_machine(foot, blue(), asked).unwrap();
        }
        shell.window_identified(foot);
        shell.mode(foot) == Some(Mode::Snapped { zone })
    });
    assert_eq!(maximized, [false, true, true]);
}

#[test]
fn an_app_opened_by_two_names_is_suggested_once() {
    let mut shell = desktop();
    let file = "[Desktop Entry]\nType=Application\nName=Mail\nExec=mail\n";
    let mail = DesktopEntry::parse("org.example.Mail.desktop", file).unwrap();
    shell.apps = Apps::new([(&mail, "")]);
    for app in ["org.example.Mail", "org.example.Mail.desktop", "kitty"] {
        shell.apply(Action::Launch { app: app.into() }).unwrap();
    }
    let hour = shell.clock.hour;
    assert_eq!(
        shell.habits.suggestions(hour, 5),
        ["org.example.Mail.desktop", "kitty"]
    );
}
