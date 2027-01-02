//! When background work waits for a fullscreen window.

use super::*;
use crate::Options;
use derisk_actions::action::Action;
use mcsapi_compositor::{ClientRequest, Shell as _};

#[test]
fn a_short_look_pauses_nothing() {
    let mut background = Background::default();
    let start = Instant::now();
    assert_eq!(background.watch(true, start), None);
    let soon = start + Duration::from_secs(2);
    assert_eq!(background.watch(true, soon), None);
    assert_eq!(background.watch(false, soon), None);
    // The time counts anew.
    let later = start + Duration::from_secs(4);
    assert_eq!(background.watch(true, later), None);
    assert!(!background.is_paused());
}

#[test]
fn it_is_told_once_and_goes_on_at_once() {
    let mut background = Background::default();
    let start = Instant::now();
    background.watch(true, start);
    let later = start + Duration::from_secs(3);
    assert_eq!(background.watch(true, later), Some(true));
    assert_eq!(background.watch(true, later), None);
    assert!(background.is_paused());
    assert_eq!(background.watch(false, later), Some(false));
    assert_eq!(background.watch(false, later), None);
}

#[test]
fn files_are_swept_every_few_minutes_and_after_a_change() {
    let mut background = Background::default();
    let start = Instant::now();
    assert!(background.sweep_due(start));
    assert!(!background.sweep_due(start + Duration::from_mins(4)));
    assert!(background.sweep_due(start + Duration::from_mins(5)));
    background.sweep_soon();
    assert!(background.sweep_due(start + Duration::from_mins(5)));
}

#[test]
fn a_search_over_a_fullscreen_window_has_everything_go_on() {
    let mut session = Session::new(&Options {
        size: (1920, 1080),
        reduced_motion: true,
        ..Options::default()
    });
    let window = session.map_window("mpv", "Film");
    session.client_request(window, ClientRequest::Fullscreen(true));
    session.pause_background();
    assert!(session.background.filled.is_some());
    let palette = |visible| Action::Palette {
        visible: Some(visible),
    };
    session.shell.apply(palette(true)).unwrap();
    session.pause_background();
    assert!(session.background.filled.is_none());
    session.shell.apply(palette(false)).unwrap();
    session.pause_background();
    assert!(session.background.filled.is_some());
    session.client_request(window, ClientRequest::Fullscreen(false));
    session.pause_background();
    assert!(session.background.filled.is_none());
}
