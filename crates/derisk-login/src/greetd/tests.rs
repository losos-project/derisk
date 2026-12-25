//! The login conversation, answered as greetd would.

mod prompts;
mod protocol;

use super::*;

const ANSWER: &str = "typed-answer";

fn login() -> Login {
    Login::new(
        "alice".into(),
        vec!["derisk-session".into()],
        vec!["XDG_SESSION_TYPE=wayland".into()],
    )
}

fn secret() -> Response {
    Response::AuthMessage {
        auth_message_type: AuthMessageType::Secret,
        auth_message: "Password: ".into(),
    }
}

fn auth_error() -> Response {
    Response::Error {
        error_type: "auth_error".into(),
        description: "pam_authenticate: AUTH_ERR".into(),
    }
}

fn at_prompt() -> Login {
    let mut login = login();
    login.submit();
    assert_eq!(login.respond(secret()), None);
    login
}

#[test]
fn password_login_starts_the_session() {
    let mut login = at_prompt();
    assert!(login.editable());
    assert_eq!(login.hint(), "Password");
    login.answer = ANSWER.into();
    assert_eq!(
        login.submit(),
        Some(Request::PostAuthMessageResponse {
            response: Some(ANSWER.into())
        })
    );
    assert!(login.answer.is_empty());
    assert_eq!(
        login.respond(Response::Success),
        Some(Request::StartSession {
            cmd: vec!["derisk-session".into()],
            env: vec!["XDG_SESSION_TYPE=wayland".into()],
        })
    );
    assert_eq!(login.respond(Response::Success), None);
    assert_eq!(login.phase(), &Phase::Started);
}

#[test]
fn no_user_name_sends_nothing() {
    let mut login = login();
    login.username = "  ".into();
    assert_eq!(login.submit(), None);
    login.username = " bob ".into();
    assert_eq!(
        login.submit(),
        Some(Request::CreateSession {
            username: "bob".into()
        })
    );
}

#[test]
fn wrong_password_asks_the_same_user_again() {
    let mut login = at_prompt();
    login.answer = ANSWER.into();
    login.submit();
    assert_eq!(login.respond(auth_error()), Some(Request::CancelSession));
    assert_eq!(login.notice().unwrap().text, "Wrong password, try again");
    assert_eq!(
        login.respond(Response::Success),
        Some(Request::CreateSession {
            username: "alice".into()
        })
    );
    assert_eq!(login.respond(secret()), None);
    assert!(login.editable());
    // The notice stays up while the user types again.
    assert!(login.notice().unwrap().error);
}

#[test]
fn info_messages_are_shown_and_acknowledged() {
    let mut login = login();
    login.submit();
    assert_eq!(
        login.respond(Response::AuthMessage {
            auth_message_type: AuthMessageType::Info,
            auth_message: "Please touch the security key".into(),
        }),
        Some(Request::PostAuthMessageResponse { response: None })
    );
    assert_eq!(
        login.notice(),
        Some(&Notice {
            text: "Please touch the security key".into(),
            error: false
        })
    );
    assert!(!login.editable());
}

#[test]
fn escape_cancels_back_to_the_user_name() {
    let mut login = at_prompt();
    login.answer = ANSWER.into();
    assert_eq!(login.back(), Some(Request::CancelSession));
    assert!(login.answer.is_empty());
    assert_eq!(login.respond(Response::Success), None);
    assert_eq!(login.phase(), &Phase::User);
    assert_eq!(login.back(), None);
}

#[test]
fn a_failed_start_goes_back_to_the_user_name() {
    let mut login = at_prompt();
    login.submit();
    login.respond(Response::Success);
    let failed = Response::Error {
        error_type: "error".into(),
        description: "session already started".into(),
    };
    assert_eq!(login.respond(failed), Some(Request::CancelSession));
    assert_eq!(login.notice().unwrap().text, "session already started");
    assert_eq!(login.respond(Response::Success), None);
    assert_eq!(login.phase(), &Phase::User);
}

#[test]
fn an_unasked_answer_cancels() {
    let mut login = at_prompt();
    assert_eq!(
        login.respond(Response::Success),
        Some(Request::CancelSession)
    );
    assert!(login.notice().unwrap().error);
}

#[test]
fn typing_is_ignored_while_waiting() {
    let mut login = login();
    login.submit();
    assert!(!login.editable());
    assert_eq!(login.submit(), None);
    assert_eq!(login.back(), None);
}

#[test]
fn losing_greetd_returns_to_the_user_name() {
    let mut login = at_prompt();
    login.answer = ANSWER.into();
    login.disconnected("broken pipe");
    assert_eq!(login.phase(), &Phase::User);
    assert!(login.answer.is_empty());
    assert_eq!(login.username, "alice");
}

fn prompt(text: &str) -> Response {
    Response::AuthMessage {
        auth_message_type: AuthMessageType::Secret,
        auth_message: text.into(),
    }
}
