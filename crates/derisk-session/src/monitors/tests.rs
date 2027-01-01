use std::sync::mpsc;

use mcsapi_compositor::{DisplayIdentity, DisplayMode};
use serde_json::json;

use super::*;
use crate::Options;

/// A 1920 by 1200 laptop with a DELL beside it.
fn desk() -> Session {
    let mode = |width, height| DisplayMode::new((width, height), 60_000);
    let laptop = vec![mode(1920, 1200), mode(1280, 800)];
    let laptop = Display::new("eDP-1".into(), DisplayIdentity::default(), laptop);
    let dell = dell("DP-1");
    let mut session = Session::new(&Options {
        size: (1920, 1200),
        ..Options::default()
    });
    session.last_tick = Some(Instant::now());
    connect(&mut session, &[dell, laptop]);
    session
}

fn dell(connector: &str) -> Display {
    let mode = |width, height| DisplayMode::new((width, height), 60_000);
    let identity = DisplayIdentity::new("DEL".into(), "DELL U2720Q".into(), "7".into());
    let modes = vec![mode(3840, 2160), mode(1920, 1080)];
    Display::new(connector.into(), identity, modes)
}

/// Connects `displays` and does what the compositor does when asked to lay
/// them out.
fn connect(session: &mut Session, displays: &[Display]) {
    session.set_displays(displays);
    settle(session);
}

fn settle(session: &mut Session) {
    for command in std::mem::take(&mut session.commands) {
        if let Command::Displays(layout) = command {
            let displays = layout.arrange(session.monitors.displays.clone());
            let size = DisplayLayout::bounds(&displays).size;
            session.set_displays(&displays);
            session.set_output((size.w, size.h));
        }
    }
}

fn areas(session: &Session) -> Vec<(i32, i32, i32, i32)> {
    let monitors = session.shell.monitors();
    let side = |a: Geometry| (a.loc.x, a.loc.y, a.size.w, a.size.h);
    monitors.map(side).collect()
}

fn ask(session: &mut Session, lines: &str, moved: Option<&str>) -> Value {
    let answer = session.monitors_asked(Some(lines), moved);
    settle(session);
    answer
}

#[test]
fn monitors_extend_the_desktop_from_the_computers_own_screen() {
    let session = desk();
    assert_eq!(areas(&session), [(0, 0, 1920, 1200), (1920, 0, 3840, 2160)]);
}

#[test]
fn a_layout_nobody_keeps_goes_back() {
    let mut session = desk();
    let lines = "monitors.monitor = 1920x1080@60.000 - main DEL DELL U2720Q 7\n";
    let answer = ask(&mut session, lines, None);
    assert_eq!(areas(&session)[0], (0, 0, 1920, 1080));
    assert_eq!(answer["monitors"][0]["label"], "DELL U2720Q");
    assert_eq!(answer["monitors"][1]["label"], "Built-in screen");
    assert_eq!(answer["monitors"][0]["modes"][0], "3840x2160@60.000");
    let (_, until) = session.monitors.trial.as_mut().unwrap();
    *until = Instant::now();
    session.arrange_monitors();
    settle(&mut session);
    assert_eq!(areas(&session)[0], (0, 0, 1920, 1200));
}

#[test]
fn a_layout_is_kept_once_the_settings_have_it() {
    let mut session = desk();
    let answer = ask(&mut session, "monitors.mirror = true\n", None);
    assert_eq!(areas(&session), [(0, 0, 1920, 1200)]);
    let kept = Settings::parse(answer["settings"].as_str().unwrap()).0;
    session.monitors_kept(&Prefs::default());
    assert!(session.monitors.trial.is_some());
    session.monitors_kept(&kept.monitors);
    assert!(session.monitors.trial.is_none());
}

#[test]
fn a_dropped_monitor_goes_beside_the_others() {
    let mut session = desk();
    // The laptop's screen, dropped over the left part of the DELL.
    let lines = "monitors.monitor = - 1920,0 on DEL DELL U2720Q 7\n\
        monitors.monitor = - 100,1000 main eDP-1\n";
    let answer = ask(&mut session, lines, Some("eDP-1"));
    assert_eq!(
        areas(&session),
        [(0, 960, 1920, 1200), (1920, 0, 3840, 2160)]
    );
    let text = answer["settings"].as_str().unwrap();
    assert!(text.contains("= - 0,960 main eDP-1\n"), "{text}");
}

#[test]
fn two_of_a_kind_are_told_apart_by_their_connectors() {
    let mut session = desk();
    let mut displays = session.monitors.displays.clone();
    displays.push(dell("DP-2"));
    connect(&mut session, &displays);
    let answer = session.monitors_asked(None, None);
    assert_eq!(answer["monitors"][1]["name"], "DEL DELL U2720Q 7 DP-1");
    assert_eq!(answer["monitors"][2]["label"], "DELL U2720Q (DP-2)");
}

/// What came to `heard`, if anything did.
fn heard(heard: &mpsc::Receiver<String>) -> Option<Value> {
    let line = heard.try_recv().ok()?;
    Some(serde_json::from_str::<Value>(&line).unwrap()["result"].take())
}

#[test]
fn a_watch_is_answered_when_a_monitor_is_plugged_in() {
    let mut session = desk();
    let seen = session.monitors_asked(None, None);
    let (reply, answers) = mpsc::channel();
    session.watch_monitors(seen.clone(), reply);
    session.arrange_monitors();
    assert_eq!(heard(&answers), None, "nothing changed");
    let mut displays = session.monitors.displays.clone();
    displays.push(dell("DP-2"));
    connect(&mut session, &displays);
    let answer = heard(&answers).unwrap();
    assert_eq!(answer["monitors"].as_array().unwrap().len(), 3);
    assert!(session.monitors.watches.is_empty());
}

#[test]
fn a_watch_that_knows_less_is_answered_at_once() {
    let mut session = desk();
    let (reply, answers) = mpsc::channel();
    session.watch_monitors(json!({"settings": "", "monitors": []}), reply);
    assert_eq!(heard(&answers), Some(session.monitors_asked(None, None)));
}
