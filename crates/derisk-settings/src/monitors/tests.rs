use derisk_settings_model::MonitorUse;

use serde_json::json;

use super::*;

/// What the session says of a laptop with a monitor beside it.
fn desk() -> Answer {
    Answer::read(&json!({
        "settings": "monitors.monitor = - 0,0 main eDP-1\n\
            monitors.monitor = 2560x1440@59.951 1920,0 on DEL DELL 7\n\
            monitors.monitor = - 0,0 main ACM Elsewhere 1\n",
        "monitors": [
            {
                "name": "eDP-1",
                "label": "Built-in screen",
                "modes": ["1920x1200@60.000"],
                "mode": "1920x1200@60.000",
                "area": [0, 0, 1920, 1200],
            },
            {
                "name": "DEL DELL 7",
                "label": "DELL",
                "modes": ["2560x1440@59.951", "2560x1440@143.912"],
                "mode": "2560x1440@59.951",
                "area": [1920, 0, 2560, 1440],
            },
        ],
    }))
    .unwrap()
}

fn ui() -> MonitorsUi {
    let mut ui = MonitorsUi::default();
    assert!(ui.answered(desk()));
    assert!(!ui.answered(desk()), "nothing new");
    ui
}

#[test]
fn the_main_monitor_is_picked_until_another_one_is() {
    let mut ui = ui();
    assert_eq!(ui.chosen().unwrap().label, "Built-in screen");
    ui.choose("DEL DELL 7");
    assert_eq!(ui.chosen().unwrap().area, Some([1920, 0, 2560, 1440]));
    ui.choose("unplugged meanwhile");
    assert_eq!(ui.chosen().unwrap().name, "eDP-1");
}

#[test]
fn another_main_monitor_leaves_other_desks_alone() {
    let change = ui().make_main("DEL DELL 7");
    let used = |name: &str| change.layout().get(name).used();
    assert_eq!(used("DEL DELL 7"), MonitorUse::Main);
    assert_eq!(used("eDP-1"), MonitorUse::On);
    assert_eq!(used("ACM Elsewhere 1"), MonitorUse::Main);
}

#[test]
fn a_resolution_goes_back_unless_it_is_kept() {
    let mut ui = ui();
    let fast = ui.monitors()[1].modes[1];
    let change = ui.show("DEL DELL 7", fast);
    assert_eq!(change.layout().get("DEL DELL 7").mode(), Some(fast));
    ui.changed(&change, desk());
    assert_eq!(ui.left(), Some(15));
    let back = ui.back().unwrap();
    assert_eq!(back.layout(), &desk().layout);
    assert_eq!(ui.left(), None);
    // Moving a monitor asks nothing.
    let moved = ui.drop_at("DEL DELL 7", (0, 1300));
    assert_eq!(moved.moved(), Some("DEL DELL 7"));
    ui.changed(&moved, desk());
    assert_eq!(ui.left(), None);
}

#[test]
fn keeping_a_layout_saves_nothing_else() {
    let path = std::env::temp_dir().join(format!("derisk-monitors-{}", std::process::id()));
    let mut app = SettingsApp::open(Some(path.clone()));
    app.settings.desktop.gaps = 20;
    let layout = ui().mirror(true).layout().clone();
    app.keep_monitors(&layout);
    let saved = Settings::load(&path).unwrap().0;
    std::fs::remove_file(path).unwrap();
    assert_eq!(saved.monitors, layout);
    assert_ne!(saved.desktop.gaps, 20);
    assert!(app.is_dirty() && app.settings.desktop.gaps == 20);
}
