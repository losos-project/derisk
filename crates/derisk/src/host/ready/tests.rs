//! What the session does with the windows of apps that wait.

use mcsapi_compositor::Shell as _;

use super::*;
use crate::host::Options;

/// A session without a compositor, in which this very process is the app.
fn session_with(app: &str) -> (Session, u32) {
    let mut session = Session::new(&Options {
        size: (1920, 1080),
        reduced_motion: true,
        ..Options::default()
    });
    let me = std::process::id();
    // Not the unit it really is in, which the session would end.
    let unit = "app-derisk-test@0.service";
    session.ready.list.started(app, unit.into(), Instant::now());
    assert!(session.ready.list.claims(me, Some(unit)));
    (session, me)
}

#[test]
fn an_unknown_processs_windows_are_shown() {
    let (mut session, _) = session_with("paint.desktop");
    assert_eq!(session.window_waits(u32::MAX), None);
}

#[test]
fn what_is_not_a_flatpak_app_is_never_waited_for() {
    let (mut session, me) = session_with("paint.desktop");
    session.waiting_drew(me);
    assert!(!session.show_ready("paint.desktop"));
    assert!(session.commands.is_empty());
}

#[test]
fn nothing_waits_where_apps_are_not_run() {
    let (mut session, me) = session_with("paint.desktop");
    session.waiting_drew(me);
    // Without --execute this is a demonstration, or a test.
    session.tick_ready();
    assert!(session.ready.list.is_empty());
}
