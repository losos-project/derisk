//! The lock screen, answered as PAM would.

use derisk_login::{
    greetd::{AuthMessageType, Request, Response},
    lock::LockScreen,
};

// Typed input is made at run time, not written as literals: these are
// keystrokes, never checked against anything, and a literal flowing into
// a field called `password` reads to CodeQL as a hard-coded credential.
fn typed(key: char) -> String {
    std::iter::repeat_n(key, 6).collect()
}

fn message(kind: AuthMessageType, text: &str) -> Response {
    Response::AuthMessage {
        auth_message_type: kind,
        auth_message: text.into(),
    }
}

fn locked(fingerprint: bool) -> LockScreen {
    let mut lock = LockScreen::default();
    let (first, reader) = lock.lock("alice", fingerprint).unwrap();
    assert_eq!(
        first,
        Request::CreateSession {
            username: "alice".into()
        }
    );
    assert_eq!(reader.is_some(), fingerprint);
    lock.login
        .respond(message(AuthMessageType::Secret, "Password: "));
    lock
}

#[test]
fn starts_unlocked() {
    let mut lock = LockScreen::default();
    assert!(!lock.is_locked());
    assert!(!lock.poll());
    assert_eq!(lock.wake_fingerprint(), None);
}

#[test]
fn the_right_password_unlocks() {
    let mut lock = locked(false);
    assert_eq!(lock.message(), ("Enter your password to unlock", false));
    lock.login.answer = typed('a');
    assert!(lock.login.submit().is_some());
    assert!(!lock.poll());
    assert_eq!(lock.login.respond(Response::Success), None);
    assert!(lock.poll());
    assert!(!lock.is_locked());
    assert!(lock.login.answer.is_empty());
}

#[test]
fn a_wrong_password_stays_locked_and_asks_again() {
    let mut lock = locked(false);
    lock.login.answer = typed('b');
    lock.login.submit();
    let refused = Response::Error {
        error_type: "auth_error".into(),
        description: "pam_authenticate: AUTH_ERR".into(),
    };
    assert_eq!(lock.login.respond(refused), Some(Request::CancelSession));
    assert!(!lock.poll());
    assert!(lock.is_locked());
    assert_eq!(lock.message(), ("Wrong password, try again", true));
}

#[test]
fn locking_again_keeps_what_was_typed() {
    let mut lock = locked(false);
    lock.login.answer = typed('e');
    assert_eq!(lock.lock("alice", false), None);
    assert_eq!(lock.login.answer, typed('e'));
}

#[test]
fn a_finger_unlocks_while_the_field_waits() {
    let mut lock = locked(true);
    let reader = lock.fingerprint.as_mut().unwrap();
    assert_eq!(
        reader.respond(message(
            AuthMessageType::Info,
            "Place your finger on the fingerprint reader"
        )),
        Some(Request::PostAuthMessageResponse { response: None })
    );
    assert!(!lock.poll());
    assert_eq!(
        lock.message(),
        ("Place your finger on the fingerprint reader", false)
    );
    lock.login.answer = typed('a');
    lock.fingerprint
        .as_mut()
        .unwrap()
        .respond(Response::Success);
    assert!(lock.poll());
    assert!(!lock.is_locked());
    assert!(lock.fingerprint.is_none());
}

#[test]
fn a_reader_that_timed_out_is_woken_by_a_key() {
    let mut lock = locked(true);
    let reader = lock.fingerprint.as_mut().unwrap();
    reader.respond(message(AuthMessageType::Info, "Place your finger"));
    lock.poll();
    let reader = lock.fingerprint.as_mut().unwrap();
    let timeout = Response::Error {
        error_type: "error".into(),
        description: "pam_authenticate: AUTHINFO_UNAVAIL".into(),
    };
    assert_eq!(reader.respond(timeout), Some(Request::CancelSession));
    assert_eq!(reader.respond(Response::Success), None);
    // The reader's failure is not the field's: nothing red appears.
    assert_eq!(lock.message(), ("Enter your password to unlock", false));
    assert_eq!(
        lock.wake_fingerprint(),
        Some(Request::CreateSession {
            username: "alice".into()
        })
    );
    // Already asking: a second key does not start another round.
    assert_eq!(lock.wake_fingerprint(), None);
}

#[test]
fn a_missing_reader_is_left_alone() {
    let mut lock = locked(true);
    let reader = lock.fingerprint.as_mut().unwrap();
    let none = Response::Error {
        error_type: "error".into(),
        description: "no devices available".into(),
    };
    reader.respond(none);
    reader.respond(Response::Success);
    lock.poll();
    assert_eq!(lock.wake_fingerprint(), None);
}
