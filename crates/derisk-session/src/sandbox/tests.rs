//! What windows from sandboxes may call themselves and do.

use derisk_actions::action::Action;
use derisk_geom::snap::SnapZone;
use derisk_ipc::ipc;
use derisk_machines::{Label, SANDBOX_ENGINE};
use derisk_shell::shell::{Mode, WindowMachine};
use mcsapi::WindowId;
use mcsapi_compositor::{KeyInput, Keysym, Modifiers, Sandbox, Shell as _};

use crate::{lock::Lock, *};

/// A session without a compositor.
struct Desk(Session);

impl Desk {
    const FIREFOX: &str = "org.mozilla.firefox";
    const GAME: &str = "org.example.Game";

    fn new() -> Self {
        Self(Session::new(&Options {
            size: (1920, 1080),
            reduced_motion: true,
            ..Options::default()
        }))
    }

    /// A window as the compositor hands it over, calling itself Firefox.
    /// `sandbox` is the engine and the app or machine its socket was for.
    fn window(&mut self, sandbox: Option<(&str, &str)>) -> WindowId {
        let window = self.0.map_window(Self::FIREFOX, "Mozilla Firefox");
        if let Some((engine, app)) = sandbox {
            let sandbox = Sandbox {
                engine: Some(engine.to_owned()),
                app_id: Some(app.to_owned()),
                instance_id: None,
            };
            self.0.window_sandbox(window, &sandbox);
        }
        self.0.window_process(window, 1);
        window
    }

    fn app(&self, window: WindowId) -> &str {
        self.0.shell.window_label(window).unwrap().0
    }
}

#[test]
fn a_sandboxed_app_is_known_by_its_sandboxs_name_for_it() {
    let mut desk = Desk::new();
    let window = desk.window(Some(("waypipe", Desk::GAME)));
    assert_eq!(desk.app(window), Desk::GAME);
    // Nor may it change its mind later.
    desk.0.set_app_id(window, "org.derisk.settings");
    assert_eq!(desk.app(window), Desk::GAME);
    assert_eq!(ipc::state(&desk.0.shell).windows[0].app_id, Desk::GAME);
    // It is an app like any other, not a machine.
    assert_eq!(desk.0.shell.window_machine(window), None);
}

#[test]
fn a_sandbox_that_names_no_app_does_not_let_the_client_choose() {
    let mut desk = Desk::new();
    let window = desk.0.map_window(Desk::FIREFOX, "");
    desk.0.window_sandbox(window, &Sandbox::default());
    assert_ne!(desk.app(window), Desk::FIREFOX);
}

#[test]
fn a_machines_window_keeps_its_own_app_and_its_machines_label() {
    let mut desk = Desk::new();
    let window = desk.window(Some((SANDBOX_ENGINE, "work")));
    assert_eq!(desk.app(window), Desk::FIREFOX);
    assert_eq!(desk.0.shell.window_machine(window).unwrap().name, "work");
}

#[test]
fn what_waits_for_an_app_is_not_done_to_one_posing_as_it() {
    let mut desk = Desk::new();
    let snapped = Mode::Snapped {
        zone: SnapZone::Left,
    };
    let launch = Action::Launch {
        app: Desk::FIREFOX.into(),
    };
    let snap = Action::Snap {
        window: None,
        zone: SnapZone::Left,
    };
    desk.0.shell.run([launch, snap]).result.unwrap();
    let posing = desk.window(Some(("waypipe", Desk::GAME)));
    assert_ne!(desk.0.shell.mode(posing), Some(snapped));
    // Nor to that app's window in a machine it was not opened in.
    let elsewhere = desk.window(Some((SANDBOX_ENGINE, "work")));
    assert_ne!(desk.0.shell.mode(elsewhere), Some(snapped));
    let real = desk.window(Some(("waypipe", Desk::FIREFOX)));
    assert_eq!(desk.0.shell.mode(real), Some(snapped));
}

#[test]
fn only_a_trusted_window_may_hold_the_shells_keys() {
    let mut desk = Desk::new();
    let viewer = desk.window(None);
    let app = desk.window(Some(("waypipe", Desk::GAME)));
    let flatpak = desk.window(Some(("org.flatpak", Desk::GAME)));
    let red = desk.window(None);
    let machine = WindowMachine {
        name: "web".into(),
        label: Label::Red,
    };
    desk.0.shell.set_window_machine(red, machine).unwrap();
    assert!(desk.0.inhibit_shortcuts(viewer));
    assert!(!desk.0.inhibit_shortcuts(app));
    assert!(!desk.0.inhibit_shortcuts(flatpak));
    assert!(!desk.0.inhibit_shortcuts(red));
}

#[test]
fn nothing_takes_the_shells_keys_from_the_shell_while_it_needs_them() {
    let mut desk = Desk::new();
    let viewer = desk.window(None);
    let palette = |visible| Action::Palette {
        visible: Some(visible),
    };
    desk.0.shell.apply(palette(true)).unwrap();
    assert!(!desk.0.inhibit_shortcuts(viewer), "palette");
    desk.0.shell.apply(palette(false)).unwrap();
    assert!(desk.0.inhibit_shortcuts(viewer));

    let (replies, _asked) = tokio::sync::mpsc::unbounded_channel();
    desk.0.polkit.push(derisk_polkit::Prompt {
        cookie: "cookie".into(),
        dialog: derisk_login::polkit::AuthDialog::default(),
        replies,
    });
    assert!(!desk.0.inhibit_shortcuts(viewer), "password");
    desk.0.polkit.clear();

    desk.0.locked_elsewhere = true;
    assert!(!desk.0.inhibit_shortcuts(viewer), "another locker");
    desk.0.locked_elsewhere = false;
    desk.0.lock = Lock::Shown;
    assert!(!desk.0.inhibit_shortcuts(viewer), "lock");
}

#[test]
fn the_fullscreen_key_is_the_shells_in_a_window_that_holds_the_others() {
    let mut desk = Desk::new();
    let viewer = desk.window(None);
    let press = |sym| KeyInput {
        sym,
        text: None,
        pressed: true,
        mods: Modifiers::default(),
    };
    assert!(desk.0.keeps_key(&press(Keysym::F11)));
    assert!(!desk.0.keeps_key(&press(Keysym::F10)));
    desk.0.key(&press(Keysym::F11));
    assert_eq!(desk.0.shell.mode(viewer), Some(Mode::Fullscreen));
}
