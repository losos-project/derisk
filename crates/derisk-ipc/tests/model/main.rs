//! Ask derisk's language model: the tools it gets, what the person is asked
//! about, and the conversation with the server, against a scripted server
//! and, when `DERISK_TEST_OLLAMA` names one, a real Ollama.

mod conversation;
mod headless;
mod real;
mod scripted;
mod tools;

use derisk_actions::conversation::{Conversation, StepStatus};
use derisk_geom::geom::rect;
use derisk_ipc::model::Config;
use derisk_shell::{
    palette::{self, History},
    shell::Shell,
};

fn config() -> Config {
    Config {
        url: "http://localhost:11434".into(),
        model: "qwen3:4b-instruct".into(),
    }
}

#[test]
fn a_model_turn_is_pending_until_it_answers() {
    let mut conversation = Conversation::default();
    let turn = conversation.start_model("what is open?", "Thinking…");
    let t = conversation.turn(turn).unwrap();
    assert!(!t.is_settled());
    assert_eq!(t.reply(), "Thinking…");
    let step = conversation
        .push_step(turn, "Click element 3".into(), None, StepStatus::Asking)
        .unwrap();
    assert_eq!(
        conversation.turn(turn).unwrap().reply(),
        "Waiting for you to allow the step above…"
    );
    conversation.set(step, StepStatus::Done);
    conversation.finish(turn, Ok("Firefox and Files.".into()));
    let t = conversation.turn(turn).unwrap();
    assert!(t.is_settled());
    assert_eq!(t.reply(), "Firefox and Files.");
    // A turn that is gone takes no more steps.
    conversation.clear();
    assert!(
        conversation
            .push_step(turn, "x".into(), None, StepStatus::Done)
            .is_none()
    );
}

#[test]
fn the_palette_offers_what_the_rules_dont_follow_to_the_model() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    shell.map_window("firefox", "News - Firefox");
    let entries = palette::entries(&shell, &[], &[]);
    // "news" matches the window, so the rules' row would only show when
    // nothing else did; offered to the model, it shows with the window.
    let query = "news";
    let hits = palette::search(&entries, query, &History::default());
    assert_ne!(hits.len(), 0);
    let mut rows = palette::rows(&shell, query);
    assert_eq!(rows.ask.as_ref().unwrap().actions.len(), 0);
    rows.offer_model("qwen3:4b-instruct");
    assert!(rows.model);
    let listed = palette::list(&entries, &hits, &rows, query);
    let ask = listed
        .iter()
        .find(|e| e.category == palette::Category::Ask)
        .expect("the model's row is listed");
    assert_eq!(ask.detail, "Press Enter to ask qwen3:4b-instruct");
    // A request the rules follow stays theirs.
    let mut rows = palette::rows(&shell, "open files");
    rows.offer_model("qwen3:4b-instruct");
    assert!(!rows.model);
    assert_eq!(rows.ask.unwrap().detail, "1 step");
}
