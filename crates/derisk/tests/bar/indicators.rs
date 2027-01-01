//! The icons the top bar shows for what is so now.

use derisk::{action::Action, geom::rect, ipc, shell::Shell};
use derisk_bar::{Chip, Indicator, Page, Press};
use derisk_shell::indicators::Teller;

use super::bar_over_the_socket;

/// Sends `line` to the shell, which has to take it.
fn sends(shell: &mut Shell, line: &str) {
    let (reply, _) = ipc::handle_line(shell, line);
    assert!(reply.contains(r#""ok":true"#), "{reply}");
}

#[test]
fn an_indicator_follows_its_state_and_leads_to_its_page() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    shell.kept_awake = true;
    let connecting = Indicator {
        id: "tor".into(),
        label: "Connecting".into(),
        svg: "<svg/>".into(),
        percent: None,
        opens: None,
    };
    let unit = Teller::Unit("tor.service".into());
    shell
        .indicators
        .told(unit.clone(), connecting.clone())
        .unwrap();
    for percent in [20, 45] {
        let line = format!(
            r#"{{"method":"register_indicator","indicator":{{"id":"apps","label":"Downloading",
            "svg":"<svg>{{percent}}</svg>","percent":{percent},
            "opens":{{"app":"org.derisk.store","action":"installed"}}}}}}"#
        );
        sends(&mut shell, &line.replace('\n', ""));
    }
    let apps = Indicator {
        id: "apps".into(),
        label: "Downloading".into(),
        svg: "<svg>{percent}</svg>".into(),
        percent: Some(45),
        opens: Some(Page {
            app: "org.derisk.store".into(),
            action: "installed".into(),
        }),
    };
    let chips = bar_over_the_socket(&mut shell, None).chips;
    let (tor, apps) = (Chip::Indicator(connecting), Chip::Indicator(apps));
    assert_eq!(chips, [tor.clone(), apps.clone(), Chip::KeptAwake]);
    assert_eq!(chips[1].label(), "Downloading: 45%");

    let press = |id: &str| Press::Indicator { id: id.into() };
    assert_eq!(
        shell.press(press("apps")),
        [Action::LaunchAction {
            app: "org.derisk.store".into(),
            id: "installed".into()
        }]
    );
    assert_eq!(shell.press(press("tor")), []);
    assert_eq!(shell.press(press("gone")), []);

    sends(&mut shell, r#"{"method":"remove_indicator","id":"apps"}"#);
    assert_eq!(shell.bar(None).chips, [tor, Chip::KeptAwake]);
    assert!(shell.indicators.remove(&unit, "tor"));
    assert_eq!(shell.bar(None).chips, [Chip::KeptAwake]);
}
