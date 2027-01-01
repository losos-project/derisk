//! What the GPUI top bar is sent, and what its clicks do.

use derisk::{
    action::Action,
    geom::rect,
    ipc,
    menu::{Menu, MenuEntry},
    shell::{Shell, WindowMachine},
};
use derisk_bar::{Bar, Chip, Drag, Hours, Press};
use derisk_machines::Label;
use serde_json::Value;

mod indicators;

fn bar_over_the_socket(shell: &mut Shell, tray: Option<u64>) -> Bar {
    let (reply, _) = ipc::handle_line(shell, &Bar::request(tray));
    let reply: Value = serde_json::from_str(&reply).unwrap();
    assert_eq!(reply["ok"], true, "{reply}");
    serde_json::from_value(reply["result"].clone()).unwrap()
}

#[test]
fn an_empty_desktop_has_a_clock_and_no_title() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    shell.clock.hour = 14;
    shell.clock.minute = 5;
    let bar = bar_over_the_socket(&mut shell, None);
    assert_eq!(bar.time, shell.clock.time_label());
    assert!(bar.focused.is_none() && bar.menus.is_empty());
    assert!(bar.tray.is_some_and(|tray| tray.is_empty()));
}

#[test]
fn the_calendar_counts_hours_as_the_clock_does_and_opens_its_settings() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    for (hours_24, hours) in [(true, Hours::WholeDay), (false, Hours::HalfDay)] {
        shell.effects.top_bar.clock.hours_24 = hours_24;
        assert_eq!(shell.bar(None).hours, hours);
    }
    let settings = Action::LaunchAction {
        app: derisk_apps::SETTINGS.into(),
        id: "calendars".into(),
    };
    assert_eq!(shell.press(Press::Calendars), [settings]);
}

#[test]
fn the_focused_window_names_the_title_and_its_buttons() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    let (window, _) = shell.map_window("org.example.notes", "Shopping list");
    let bar = shell.bar(Some(shell.tray.generation()));
    let focused = bar.focused.expect("the new window has focus");
    assert_eq!(focused.window, window.get());
    assert_eq!(focused.title, "Shopping list");
    assert!(focused.machine.is_none());
    // The tray did not change since the asker's generation: no icons sent.
    assert!(bar.tray.is_none());
}

#[test]
fn an_apps_own_menu_opens_from_the_title_and_the_others_stand_beside_it() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    let (window, _) = shell.map_window("org.example.notes", "Notes");
    let menu = |title: &str| Menu {
        title: title.into(),
        entries: vec![MenuEntry::item("x", "X")],
    };
    shell
        .menus
        .register(window.get(), vec![menu("Notes"), menu("File")]);
    let bar = shell.bar(None);
    assert_eq!(bar.app_menu.map(|menu| menu.title), Some("Notes".into()));
    let titles: Vec<_> = bar.menus.iter().map(|menu| menu.title.as_str()).collect();
    assert_eq!(titles, ["File", "Window"]);
}

#[test]
fn failed_services_and_a_kept_awake_screen_show_as_chips() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    shell.failed_units = vec!["a.service".into(), "b.service".into()];
    shell.kept_awake = true;
    let chips = shell.bar(None).chips;
    assert_eq!(chips, [Chip::KeptAwake, Chip::Failed { count: 2 }]);
    assert_eq!(chips[1].label(), "2 failed services");
}

#[test]
fn a_press_stands_for_the_action_the_old_bar_took() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    assert_eq!(
        shell.press(Press::Overview),
        [Action::Overview { visible: None }]
    );
    assert_eq!(
        shell.press(Press::Close { window: 3 }),
        [Action::Close { window: Some(3) }]
    );
    assert_eq!(
        shell.press(Press::Tray {
            id: "net".into(),
            item: Some("quit".into())
        }),
        [Action::ActivateTray {
            id: "net".into(),
            item: Some("quit".into())
        }]
    );
}

#[test]
fn dragging_the_title_moves_the_focused_window() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    let (window, _) = shell.map_window("org.example.notes", "Notes");
    let before = shell.placements()[0].frame;
    let title = |drag, x, y| Press::Title { drag, x, y };
    assert_eq!(shell.press(title(Drag::Start, 200, 10)).len(), 0);
    shell.press(title(Drag::Move, 400, 300));
    shell.press(title(Drag::End, 400, 300));
    let placement = shell
        .placements()
        .into_iter()
        .find(|p| p.window == window)
        .unwrap();
    assert_ne!(placement.frame, before, "the window moved");
}

#[test]
fn a_press_is_sent_as_one_request_line() {
    let line = Press::Machines.request();
    assert_eq!(line, r#"{"method":"press","press":{"press":"machines"}}"#);
}

#[test]
fn a_press_needs_a_live_desktop() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    let (reply, _) = ipc::handle_line(&mut shell, &Press::Overview.request());
    assert!(reply.contains("needs a live desktop"), "{reply}");
}

#[test]
fn a_machines_window_leads_with_its_label_and_running_ones_show_as_chips() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    let (window, _) = shell.map_window("editor", "notes.md");
    let machine = WindowMachine {
        name: "work".into(),
        label: Label::Blue,
    };
    assert_eq!(shell.bar(None).chips.len(), 0);
    shell.set_window_machine(window, machine.clone()).unwrap();
    shell.machines.on = vec![(machine, false)];
    let bar = shell.bar(None);
    let focused = bar.focused.unwrap();
    assert_eq!(focused.title, "notes.md");
    assert_eq!(focused.machine.unwrap().name, "work");
    let [Chip::Machine { machine, .. }] = &bar.chips[..] else {
        panic!("{:?}", bar.chips);
    };
    let blue = derisk::icons::machine_colour(Label::Blue);
    assert_eq!(machine.rgb, [blue.r(), blue.g(), blue.b()]);
}

#[test]
fn an_app_whose_machine_boots_says_so_whether_machines_show_or_not() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    shell.machines.opening = vec!["Maps".into()];
    let chips = bar_over_the_socket(&mut shell, None).chips;
    assert_eq!(chips, [Chip::Opening { app: "Maps".into() }]);
    assert_eq!(chips[0].label(), "Maps is starting");

    shell.machines.opening.clear();
    let machine = WindowMachine {
        name: "work".into(),
        label: Label::Blue,
    };
    shell.machines.on = vec![(machine, true)];
    let chips = bar_over_the_socket(&mut shell, None).chips;
    assert_eq!(chips[0].label(), "work is starting");
}

#[test]
fn a_bar_at_the_top_makes_way_for_the_displays_notch() {
    use derisk_settings_model::{BarPosition, Notch};
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    assert!(shell.bar(None).room.notch() <= 0.0);
    shell.set_notch(0.115);
    assert!((shell.bar(None).room.notch() - 147.0).abs() < f32::EPSILON);
    shell.effects.top_bar.set_notch(Notch::Width(185));
    assert!((shell.bar(None).room.notch() - 185.0).abs() < f32::EPSILON);
    shell.effects.top_bar.set_notch(Notch::Width(0));
    assert!(shell.bar(None).room.notch() <= 0.0);
    shell.effects.top_bar.set_notch(Notch::Automatic);
    shell.effects.top_bar.position = BarPosition::Bottom;
    assert!(shell.bar(None).room.notch() <= 0.0);
}
