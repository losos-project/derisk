//! Tests of the session host.

use std::{
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

use mcsapi::WindowId;
use mcsapi_compositor::{self as compositor, ClientRequest, Role, Shell as _};

use super::{lock_watch::sleep_unless_stopped, *};

#[test]
fn retry_sleep_ends_early_when_stopped() {
    let stopping = AtomicBool::new(true);
    let start = Instant::now();
    assert!(!sleep_unless_stopped(Duration::from_secs(30), &stopping));
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[test]
fn retry_sleep_goes_on_when_not_stopped() {
    let stopping = AtomicBool::new(false);
    assert!(sleep_unless_stopped(Duration::from_millis(150), &stopping));
}

#[test]
fn runtime_roles_parse() {
    assert_eq!(parse_role("app"), Ok(Role::App));
    assert_eq!(parse_role("overlay"), Ok(Role::Overlay));
    assert_eq!(
        parse_role("panel:bottom:48"),
        Ok(Role::Panel {
            edge: compositor::Edge::Bottom,
            size: 48,
            keyboard: false,
        })
    );
    assert_eq!(
        parse_role("panel:left:64:keyboard"),
        Ok(Role::Panel {
            edge: compositor::Edge::Left,
            size: 64,
            keyboard: true,
        })
    );
    for bad in [
        "",
        "panel",
        "panel:top",
        "panel:up:32",
        "panel:top:0",
        "overlay:x",
        "app:top:3",
    ] {
        assert!(parse_role(bad).is_err(), "{bad}");
    }
}

#[test]
fn an_unlisted_machines_window_waits_behind_the_one_in_use() {
    let mut session = Session::new(&Options {
        size: (1920, 1080),
        ..Options::default()
    });
    let used = session.map_window("terminal", "sh");
    session.window_process(used, 1);
    let guest = session.map_window("foot", "Foot");
    let sandbox = compositor::Sandbox {
        engine: Some(derisk_machines::SANDBOX_ENGINE.into()),
        app_id: Some("no such machine".into()),
        instance_id: None,
    };
    session.window_sandbox(guest, &sandbox);
    session.window_process(guest, 1);
    assert_eq!(session.shell.focused(), Some(used));
    session.client_request(guest, ClientRequest::Maximize);
    assert_eq!(session.shell.focused(), Some(used));
    let wanting: Vec<WindowId> = session.shell.wanting_attention().collect();
    assert_eq!(wanting, [guest]);
}
