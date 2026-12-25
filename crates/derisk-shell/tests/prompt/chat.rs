//! The conversation with the assistant.

use derisk_actions::{action::Action, conversation::Source, systemd::SessionOp};
use derisk_shell::{
    prompt::{Ask, Press, Prompt},
    shell::Shell,
};

use super::Open;

#[test]
fn requests_go_to_the_assistant_and_show_the_conversation() {
    let ask = |text: &str, confirmed| Ask {
        text: text.into(),
        confirmed,
    };
    let mut open = Open::empty();
    let before = open.prompt.revision();
    let request = "open kitty then go to workspace 2";
    // The palette stays open: the request runs in the conversation.
    assert_eq!(open.enter(request).len(), 0);
    assert!(open.prompt.chat());
    assert_eq!(open.prompt.query(), "");
    assert_ne!(open.prompt.revision(), before);
    assert_eq!(open.prompt.take_asks(), [ask(request, false)]);
    open.shell
        .ask(request, Source::User, false)
        .into_result()
        .unwrap();
    let turns = open.prompt.turns(&open.shell);
    assert!(matches!(turns[..], [(turn, true)] if turn.request == request));

    // Follow-ups go straight to the assistant, and shutting down needs a
    // second Enter.
    assert_eq!(open.enter("shut down").len(), 0);
    assert_eq!(open.prompt.take_asks(), []);
    open.press(Press::Enter);
    assert_eq!(open.prompt.take_asks(), [ask("shut down", true)]);

    // Backspace on an empty field goes back to searching.
    open.press(Press::Back);
    let actions = open.enter("lock screen");
    let locks = |action: &Action| {
        matches!(
            action,
            Action::Session {
                op: SessionOp::Lock,
                ..
            }
        )
    };
    assert!(locks(&actions[0]), "{actions:?}");
}

#[test]
fn a_question_mark_opens_the_conversation() {
    let mut open = Open::empty();
    open.prompt.typed("?");
    assert!(open.prompt.chat());
    open.enter("lock");
    assert_eq!(open.prompt.take_asks()[0].text, "lock");
}

#[test]
fn a_new_conversation_leaves_the_old_turns_out_and_stops_the_model() {
    let mut open = Open::empty();
    open.enter("?open kitty");
    open.answer();
    assert_eq!(open.prompt.turns(&open.shell).len(), 1);
    open.press(Press::Clear);
    assert_eq!(open.prompt.turns(&open.shell).len(), 0);
    assert_eq!(open.prompt.take_model_answers(), (vec![], true));
    // Nothing asks, so there is nothing to allow.
    open.press(Press::Allow(true));
    open.press(Press::Enter);
    assert_eq!(open.prompt.take_model_answers(), (vec![], false));
}

#[test]
fn a_finished_request_lets_the_palette_go() {
    let window = |shell: &mut Shell| {
        shell.map_window("files", "Files");
    };
    let mut open = Open::new(Prompt::default(), window);
    assert!(!open.prompt.went_through(&open.shell));
    open.enter("?snap it left");
    assert!(!open.prompt.went_through(&open.shell));
    open.answer();
    assert!(open.prompt.went_through(&open.shell));
    // Typing something else keeps it.
    open.prompt.typed("and");
    assert!(!open.prompt.went_through(&open.shell));
    open.prompt.typed("");
    assert!(!open.prompt.went_through(&open.shell));

    // So does a request that failed.
    open.enter("frobnicate the flux");
    for ask in open.prompt.take_asks() {
        let outcome = open.shell.ask(&ask.text, Source::User, ask.confirmed);
        assert!(outcome.into_result().is_err());
    }
    assert!(!open.prompt.went_through(&open.shell));
}
