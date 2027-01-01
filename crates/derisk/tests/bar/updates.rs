//! The updates the top bar shows while they download.

use derisk::{action::Action, geom::rect, ipc, shell::Shell};
use derisk_bar::{Chip, Press, Update, Updated};
use derisk_shell::updates::Teller;

use super::bar_over_the_socket;

#[test]
fn updates_show_beside_the_clock_while_they_download() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    let system = Update {
        of: Updated::System,
        percent: None,
    };
    let unit = Teller::Unit("system.service".into());
    shell.updates.told(unit.clone(), Some(system));
    let (reply, _) = ipc::handle_line(&mut shell, r#"{"method":"register_updates","percent":45}"#);
    assert!(reply.contains(r#""ok":true"#), "{reply}");
    shell.kept_awake = true;
    let chips = bar_over_the_socket(&mut shell, None).chips;
    let apps = Update {
        of: Updated::Apps,
        percent: Some(45),
    };
    assert_eq!(
        chips,
        [
            Chip::Updating(system),
            Chip::Updating(apps),
            Chip::KeptAwake
        ]
    );
    assert_eq!(chips[0].label(), "Downloading a system update");
    assert_eq!(chips[1].label(), "Downloading app updates: 45%");
    let opened = |of, app: &str, id: &str| {
        let actions = Shell::new(rect(0, 0, 1280, 800), false).press(Press::Updates { of });
        assert_eq!(
            actions,
            [Action::LaunchAction {
                app: app.into(),
                id: id.into()
            }]
        );
    };
    opened(Updated::System, "org.derisk.settings", "system");
    opened(Updated::Apps, "org.derisk.store", "installed");

    shell.updates.told(unit, None);
    assert_eq!(
        shell.bar(None).chips,
        [Chip::Updating(apps), Chip::KeptAwake]
    );
}
