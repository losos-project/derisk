//! The installer's and first-boot setup's rules, without a screen: languages,
//! layouts and time zones, the account form, the commands that save it, the
//! installer backend's protocol and where the pages go on a screen.

mod account;
mod locale;

use derisk::{
    install::{self, Event, Request},
    setup::{self, Step},
};

#[test]
fn steps_run_in_order() {
    assert_eq!(Step::Language.back(), None);
    assert_eq!(Step::Language.next(), Step::Keyboard);
    assert_eq!(Step::Account.next(), Step::Applying);
    assert_eq!(Step::Account.back(), Some(Step::Network));
    assert_eq!(Step::Applying.index(), Step::PAGES.len());
}

#[test]
fn setup_runs_only_without_regular_users() {
    assert!(!setup::has_regular_users(""));
    let homed = "\u{1e}{\"userName\":\"ada\",\"disposition\":\"regular\"}\n";
    assert!(setup::has_regular_users(homed));
}

#[test]
fn a_password_question_is_matched_to_the_process_asking() {
    // What systemd 261's ask_password_agent() writes for homectl.
    let ask = "[Ask]\nPID=1875\nSocket=/run/systemd/ask-password/sck.5b0c\n\
               AcceptCached=0\nEcho=0\nNotAfter=0\nSilent=0\nIcon=user-home\n\
               Message=Please enter new password for user matus:\n";
    assert_eq!(
        setup::ask_socket(ask, 1875),
        Some("/run/systemd/ask-password/sck.5b0c".into())
    );
    assert_eq!(setup::ask_socket(ask, 18), None);
    assert_eq!(setup::ask_socket("[Ask]\nPID=1875\n", 1875), None);
    assert_eq!(setup::ask_socket("", 1875), None);
}

#[test]
fn quality_messages_become_sentences() {
    assert_eq!(
        setup::sentence("The password is shorter than 8 characters"),
        "The password is shorter than 8 characters."
    );
    assert_eq!(setup::sentence("Already one. "), "Already one.");
}

#[test]
fn a_refused_password_shows_homeds_reason() {
    let cancelled = "Password too weak: The password is shorter than 8 characters\n\
                     (Use --enforce-password-policy=no to turn off password quality checks for this account.)\n\
                     Failed to acquire password: Operation canceled\n";
    assert_eq!(
        setup::task_failure(cancelled),
        Some("Password too weak: The password is shorter than 8 characters")
    );
    assert_eq!(
        setup::task_failure("Warning: x\nFailed to set locale: Access denied\n"),
        Some("Failed to set locale: Access denied")
    );
    assert_eq!(
        setup::task_failure("Failed to acquire password: Operation canceled\n"),
        Some("Failed to acquire password: Operation canceled")
    );
    assert_eq!(setup::task_failure(" \n"), None);
}

#[test]
fn a_report_round_trips() {
    assert_eq!(
        install::request_line(&Request::Report),
        "{\"method\":\"report\"}\n"
    );
    assert_eq!(
        install::request_line(&Request::ReportSend {
            note: "It froze".into()
        }),
        "{\"method\":\"report_send\",\"note\":\"It froze\"}\n"
    );
    assert_eq!(
        install::request_line(&Request::ReportCancel),
        "{\"method\":\"report_cancel\"}\n"
    );
    assert_eq!(
        install::parse_event(
            "{\"event\":\"report\",\"repository\":\"o/r\",\"title\":\"T\",\"body\":\"B\"}"
        ),
        Some(Event::Report {
            repository: "o/r".into(),
            title: "T".into(),
            body: "B".into(),
        })
    );
    assert_eq!(
        install::parse_event(
            "{\"event\":\"report_sign_in\",\"uri\":\"https://github.com/login/device\",\"code\":\"WDJB-MJHT\"}"
        ),
        Some(Event::ReportSignIn {
            uri: "https://github.com/login/device".into(),
            code: "WDJB-MJHT".into(),
        })
    );
    assert_eq!(
        install::parse_event("{\"event\":\"reported\",\"url\":\"https://x/7\"}"),
        Some(Event::Reported {
            url: "https://x/7".into(),
            existing: false,
        })
    );
    assert_eq!(
        install::parse_event("{\"event\":\"report_failed\",\"message\":\"declined\"}"),
        Some(Event::ReportFailed {
            message: "declined".into()
        })
    );
}
