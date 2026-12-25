//! PAM's prompts beyond a password, and unlocking.

use super::*;

#[test]
fn prompts_are_read_from_the_modules_texts() {
    assert_eq!(Ask::of("Password: "), Ask::Password);
    assert_eq!(Ask::of("Current password: "), Ask::Password);
    assert_eq!(Ask::of("New password: "), Ask::NewPassword);
    assert_eq!(Ask::of("Retype new password: "), Ask::NewPassword);
    assert_eq!(Ask::of("Verification code: "), Ask::Code);
    assert_eq!(Ask::of("Security token PIN: "), Ask::Pin);
    assert_eq!(Ask::of("Sorry, retry security token PIN: "), Ask::Pin);
    assert_eq!(Ask::of("Recovery key: "), Ask::Other);
}

#[test]
fn a_code_after_the_password_gets_its_own_words() {
    let mut login = at_prompt();
    login.answer = ANSWER.into();
    login.submit();
    assert_eq!(login.respond(prompt("Verification code: ")), None);
    assert_eq!(login.ask(), Some(Ask::Code));
    assert_eq!(login.hint(), "Verification code");
    assert_eq!(login.status(), "Enter the code from your authenticator app");
    login.answer = "123456".into();
    login.submit();
    login.respond(auth_error());
    assert_eq!(
        login.notice().unwrap().text,
        "Wrong password or code, try again"
    );
    // The retry starts a fresh round: a plain wrong password next time
    // is called that again.
    login.respond(Response::Success);
    login.respond(secret());
    login.answer = ANSWER.into();
    login.submit();
    login.respond(auth_error());
    assert_eq!(login.notice().unwrap().text, "Wrong password, try again");
}

#[test]
fn an_expired_password_is_changed_in_the_same_conversation() {
    let mut login = at_prompt();
    login.answer = ANSWER.into();
    login.submit();
    let expired = Response::AuthMessage {
        auth_message_type: AuthMessageType::Error,
        auth_message: "Password expired, change required.".into(),
    };
    assert_eq!(
        login.respond(expired),
        Some(Request::PostAuthMessageResponse { response: None })
    );
    assert_eq!(login.respond(prompt("New password: ")), None);
    assert_eq!(login.status(), "Choose a new password");
    assert_eq!(login.hint(), "New password");
    // The reason stays up while the new password is typed.
    assert_eq!(
        login.notice().unwrap().text,
        "Password expired, change required."
    );
    login.answer = ANSWER.into();
    login.submit();
    assert_eq!(login.respond(prompt("Retype new password: ")), None);
    login.answer = ANSWER.into();
    login.submit();
    assert!(matches!(
        login.respond(Response::Success),
        Some(Request::StartSession { .. })
    ));
}

#[test]
fn a_refused_new_password_says_so() {
    let mut login = at_prompt();
    login.answer = ANSWER.into();
    login.submit();
    login.respond(prompt("New password: "));
    login.answer = ANSWER.into();
    login.submit();
    login.respond(auth_error());
    assert_eq!(
        login.notice().unwrap().text,
        "The new password was not accepted, try again"
    );
}

#[test]
fn unlocking_ends_without_a_session_to_start() {
    let mut login = Login::unlock("alice".into());
    assert!(login.is_unlock());
    assert_eq!(
        login.submit(),
        Some(Request::CreateSession {
            username: "alice".into()
        })
    );
    login.respond(secret());
    assert_eq!(login.status(), "Enter your password to unlock");
    login.answer = ANSWER.into();
    login.submit();
    assert_eq!(login.respond(Response::Success), None);
    assert_eq!(login.phase(), &Phase::Started);
}

#[test]
fn an_unlock_that_stopped_offers_to_try_again() {
    let mut login = Login::unlock("alice".into());
    login.submit();
    let unavailable = Response::Error {
        error_type: "error".into(),
        description: "no fingerprint reader".into(),
    };
    assert_eq!(login.respond(unavailable), Some(Request::CancelSession));
    assert_eq!(login.respond(Response::Success), None);
    assert_eq!(login.phase(), &Phase::User);
    assert_eq!(login.hint(), "Press Enter to try again");
    assert!(login.submit().is_some());
}

#[test]
fn a_pin_alone_is_called_a_pin() {
    let mut login = login();
    login.submit();
    login.respond(prompt("Security token PIN: "));
    assert_eq!(login.hint(), "Security key PIN");
    login.answer = "1234".into();
    login.submit();
    login.respond(auth_error());
    assert_eq!(login.notice().unwrap().text, "Wrong PIN, try again");
}
