//! Which requests leave the screen as it is.

use derisk_ipc::ipc::Request;

#[test]
fn a_question_only_looks_and_an_action_does_not() {
    for question in [
        r#"{"method":"state"}"#,
        r#"{"method":"tools"}"#,
        r#"{"method":"bar","tray":3}"#,
    ] {
        assert!(Request::only_looks(question), "{question}");
    }
    for other in [
        r#"{"method":"dispatch","actions":[]}"#,
        r#"{"method":"remove_widget","id":"a"}"#,
        r#"{"method":"screenshot"}"#,
        "nonsense",
    ] {
        assert!(!Request::only_looks(other), "{other}");
    }
}
