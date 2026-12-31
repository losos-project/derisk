use serde_json::{Value, json};

use super::Risk;
use crate::{EnhancedAssistanceStep, glance::Glance};

struct Case {
    role: &'static str,
    name: &'static str,
    typed: &'static str,
}

impl Case {
    const fn new(role: &'static str, name: &'static str, typed: &'static str) -> Self {
        Self { role, name, typed }
    }

    /// The question before `step` for the one element there is.
    fn asks(&self, step: Value) -> Option<String> {
        let screen = json!({"elements": [
            {"id": 1, "role": "label", "name": "This cannot be undone", "window": 2},
            {"id": 7, "role": self.role, "name": self.name, "focused": true, "window": 2,
             "bounds": {"x": 0, "y": 0, "w": 50, "h": 20}},
        ]});
        let step: EnhancedAssistanceStep = serde_json::from_value(step).expect("a step");
        Risk::question(&step, Glance(&screen), self.typed)
    }

    fn clicked(role: &'static str, name: &'static str, note: &str) -> Option<String> {
        Self::new(role, name, "").asks(json!({"step": "click", "x": 5, "y": 5, "note": note}))
    }
}

#[test]
fn a_button_that_sends_or_deletes_is_asked_about_and_others_are_not() {
    for name in [
        "Send",
        "Delete forever",
        "Place order",
        "OK",
        "Empty Trash…",
    ] {
        let pressed = Case::new("button", name, "");
        let act = json!({"step": "act", "element": 7, "action": "click"});
        assert!(pressed.asks(act).is_some(), "{name}");
        assert!(Case::clicked("button", name, "").is_some(), "{name}");
    }
    for name in ["Files", "Sent", "Sender", "Order by name", "Trash", "Reply"] {
        assert_eq!(Case::clicked("button", name, "Open it"), None, "{name}");
    }
    assert_eq!(Case::clicked("text_input", "Send a message", ""), None);
    assert_eq!(Case::clicked("window", "Delete.txt", "Open Edit"), None);
}

#[test]
fn the_note_tells_what_a_button_without_an_english_name_does() {
    assert_eq!(
        Case::clicked("button", "Odoslať", "Send the message."),
        Some("Send the message?".to_owned())
    );
    assert!(Case::clicked("window", "Mail", "Delete the draft").is_some());
    assert_eq!(
        Case::clicked("button", "Hľadať", "Search for deleted files"),
        None
    );
}

#[test]
fn enter_is_asked_about_where_it_sends_or_runs_something_final() {
    let enter = json!({"step": "key", "name": "enter"});
    let asks = |role, name, typed| Case::new(role, name, typed).asks(enter.clone());
    assert_eq!(
        asks("text_input", "Message Jana", "Ahoj!"),
        Some("Send “Ahoj!”?".to_owned())
    );
    assert_eq!(
        asks("terminal", "Terminal", "sudo rm -rf notes"),
        Some("Run “sudo rm -rf notes”?".to_owned())
    );
    assert!(asks("window", "Some app", "Ahoj!").is_some());
    assert!(asks("button", "Send", "").is_some());
    assert_eq!(asks("terminal", "Terminal", "ls farm"), None);
    assert_eq!(asks("search_input", "Search", "cats"), None);
    assert_eq!(asks("window", "Some app", ""), None);

    let line = json!({"step": "type", "text": "Ahoj!\n"});
    assert!(Case::new("text_input", "Reply", "").asks(line).is_some());
}

#[test]
fn delete_is_only_harmless_in_a_text() {
    let delete = json!({"step": "key", "name": "Delete"});
    assert!(
        Case::new("list_item", "notes.txt", "")
            .asks(delete.clone())
            .is_some()
    );
    assert_eq!(Case::new("text_input", "Name", "").asks(delete), None);
    let send = json!({"step": "key", "name": "enter", "modifiers": ["ctrl"]});
    assert!(Case::new("text_input", "Body", "").asks(send).is_some());
}

#[test]
fn a_focused_button_is_asked_about_whatever_key_presses_it() {
    let key = |name: &str| json!({"step": "key", "name": name});
    let held = |name: &str| json!({"step": "key", "name": name, "modifiers": ["Control"]});
    let text = |text: &str| json!({"step": "type", "text": text});
    let steps = || {
        let keys = ["enter", "Return", "space", "shift+space", "ctrl+m", "d"].map(key);
        let typed = [" ", "\n", "\r", "d"].map(text);
        keys.into_iter().chain(["m", "J"].map(held)).chain(typed)
    };
    for step in steps() {
        let asks = |role, name| Case::new(role, name, "").asks(step.clone());
        assert_eq!(
            asks("button", "Delete forever"),
            Some("Press “Delete forever”?".to_owned()),
            "{step}"
        );
        assert_eq!(asks("button", "Open"), None, "{step}");
        assert_eq!(asks("search_input", "Search"), None, "{step}");
        assert_eq!(asks("window", "Delete.txt"), None, "{step}");
    }
    let noted = json!({"step": "key", "name": "space", "note": "Send the message."});
    assert!(Case::new("button", "Odoslať", "").asks(noted).is_some());
}

#[test]
fn whatever_runs_the_line_in_a_terminal_is_asked_about() {
    let run = Some("Run “rm -rf ~”?".to_owned());
    for role in ["terminal", "window"] {
        let typed = Case::new(role, "Terminal", "rm -rf ~");
        for name in ["enter", "ctrl+m", "ctrl+j", "control+M", "ctrl+o"] {
            assert_eq!(typed.asks(json!({"step": "key", "name": name})), run);
        }
        for text in ["\r", "\n", "\rls\r"] {
            assert_eq!(typed.asks(json!({"step": "type", "text": text})), run);
        }
        let whole = json!({"step": "type", "text": "ls\rrm -rf ~\r"});
        assert_eq!(Case::new(role, "Terminal", "").asks(whole), run);
    }
    let send = json!({"step": "key", "name": "control+return"});
    assert!(Case::new("text_input", "Body", "").asks(send).is_some());
}

#[test]
fn text_that_presses_keys_out_of_sight_is_asked_about() {
    let asks =
        |text| Case::new("text_input", "Name", "").asks(json!({"step": "type", "text": text}));
    for text in ["Jana\t ", "Jana\t\r", "\u{7f}", "\u{1b}"] {
        assert!(asks(text).is_some(), "{text:?}");
    }
    for text in ["Jana\tMrkva", "Jana Mrkva\t", "Jana\n"] {
        assert_eq!(asks(text), None, "{text:?}");
    }
}
