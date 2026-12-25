//! Locking, suspending and ending the session through logind.

use derisk::systemd::{self, SessionOp};

#[test]
fn session_ops_go_through_logind_and_the_user_manager() {
    assert_eq!(
        systemd::session_argv(SessionOp::Lock, Some("3")),
        ["loginctl", "lock-session", "3"]
    );
    assert_eq!(
        systemd::session_argv(SessionOp::Suspend, None),
        ["systemctl", "suspend"]
    );
    assert_eq!(
        systemd::session_argv(SessionOp::Logout, None),
        ["systemctl", "--user", "stop", "derisk-session.target"]
    );
    assert!(SessionOp::Reboot.is_destructive());
    assert!(!SessionOp::Lock.is_destructive());
}

#[test]
fn parses_the_session_object_path() {
    assert_eq!(
        systemd::parse_object_path("o \"/org/freedesktop/login1/session/_32\"\n").as_deref(),
        Some("/org/freedesktop/login1/session/_32")
    );
    assert_eq!(systemd::parse_object_path("s \"nope\""), None);
    assert_eq!(systemd::parse_object_path(""), None);
}

#[test]
fn waits_for_logind_lock_on_this_session() {
    let argv = systemd::lock_signal_argv("/org/freedesktop/login1/session/_32");
    assert_eq!(&argv[..3], ["busctl", "--system", "wait"]);
    assert!(argv.ends_with(&[
        "/org/freedesktop/login1/session/_32".to_owned(),
        "org.freedesktop.login1.Session".to_owned(),
        "Lock".to_owned(),
    ]));
    let hint = systemd::locked_hint_argv("/p", true);
    assert!(hint.ends_with(&[
        "SetLockedHint".to_owned(),
        "b".to_owned(),
        "true".to_owned()
    ]));
    assert_eq!(
        systemd::session_path_argv("3").last().map(String::as_str),
        Some("3")
    );
}

#[test]
fn reads_what_logind_can_do() {
    assert!(systemd::parse_can("s \"yes\"\n"));
    assert!(systemd::parse_can("s \"challenge\""));
    assert!(!systemd::parse_can("s \"na\""));
    assert!(!systemd::parse_can("s \"no\""));
    assert!(!systemd::parse_can(""));
    assert_eq!(
        systemd::can_hibernate_argv().last().map(String::as_str),
        Some("CanHibernate")
    );
}
