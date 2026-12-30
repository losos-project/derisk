//! What the other side's requests mean to PAM.

use std::os::unix::net::UnixStream;

use derisk_pam::Conversation as _;

use super::*;

/// A conversation, and the greeter's end of it with `request` already sent.
fn answered_by(request: &Request) -> (Conversation, UnixStream) {
    let (ours, mut greeters) = UnixStream::pair().unwrap();
    greetd::write_request(&mut greeters, request).unwrap();
    (Conversation::new(Some(Box::new(ours))), greeters)
}

/// The answer to a password prompt, and how the conversation ended, as
/// cancelled, unexpected and broken.
fn ask(conversation: &mut Conversation) -> (Option<String>, [bool; 3]) {
    let answer = conversation.ask(Style::Secret, "Password: ");
    (
        answer.map(|answer| answer.to_string()),
        [
            conversation.cancelled,
            conversation.unexpected,
            conversation.broken,
        ],
    )
}

#[test]
fn an_answer_is_given_as_it_came() {
    for (response, given) in [(Some("correct horse"), "correct horse"), (None, "")] {
        let response = response.map(str::to_owned);
        let (mut conversation, mut greeters) =
            answered_by(&Request::PostAuthMessageResponse { response });
        assert_eq!(ask(&mut conversation), (Some(given.to_owned()), [false; 3]));
        match greetd::read_response(&mut greeters).unwrap() {
            Response::AuthMessage {
                auth_message_type: AuthMessageType::Secret,
                auth_message,
            } => assert_eq!(auth_message, "Password: "),
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn a_cancel_and_a_request_out_of_turn_end_it() {
    let (mut conversation, _greeters) = answered_by(&Request::CancelSession);
    assert_eq!(ask(&mut conversation), (None, [true, false, false]));
    let again = Request::CreateSession {
        username: "ada".into(),
    };
    let (mut conversation, _greeters) = answered_by(&again);
    assert_eq!(ask(&mut conversation), (None, [false, true, false]));
}

#[test]
fn a_greeter_that_is_gone_breaks_it() {
    let (ours, greeters) = UnixStream::pair().unwrap();
    drop(greeters);
    let mut conversation = Conversation::new(Some(Box::new(ours)));
    assert_eq!(ask(&mut conversation), (None, [false, false, true]));
}

#[test]
fn after_hanging_up_nobody_is_asked() {
    let (mut conversation, _greeters) = answered_by(&Request::CancelSession);
    conversation.hang_up();
    assert_eq!(ask(&mut conversation), (None, [false; 3]));
}
