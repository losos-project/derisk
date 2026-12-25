//! The conversation with the server, and the tools run on the way.

use derisk_actions::conversation::{Source, StepStatus};
use derisk_ipc::model::{self, ServerError};
use serde_json::json;

use super::{
    config,
    headless::{Headless, window_of},
    scripted::{Scripted, calls, says},
};

#[test]
fn the_model_looks_acts_and_answers() {
    let mut desktop = Headless::new("put files on the left");
    let files = window_of(&desktop.shell, "org.derisk.files");
    let mut server = Scripted::new([
        // A model that sends no arguments at all still gets the desktop.
        Ok(calls(&[("get_desktop", json!(null))])),
        Ok(calls(&[(
            "snap_window",
            json!({"zone": "left", "window": files}),
        )])),
        Ok(says("Files is on the left.")),
    ]);
    let answer = model::converse(
        &config(),
        "put files on the left",
        &mut server,
        &mut desktop,
    );
    assert_eq!(answer, Ok("Files is on the left.".into()));
    // The session ends the turn with it.
    let turn = desktop.turn;
    desktop.shell.conversation.finish(turn, answer);

    // The first request carries the request and offers the tools; the
    // transport adds the instructions.
    assert_eq!(server.asked[0].0, "qwen3:4b-instruct");
    assert!(server.asked[0].1 > 10);
    let first = &server.sent[0];
    assert_eq!(first[0]["role"], "user");
    assert_eq!(first[0]["content"], "put files on the left");
    // Each later one adds the call and what it returned, under its ID.
    let second = &server.sent[1];
    assert_eq!(second[1]["role"], "assistant");
    assert_eq!(second[2]["role"], "tool");
    assert_eq!(second[2]["tool_call_id"], "call_0");
    assert!(
        second[2]["content"]
            .as_str()
            .unwrap()
            .contains(&format!("window {files}: "))
    );

    // The turn shows a step per tool, done, then the answer.
    let shell = desktop.shell;
    let turn = shell.conversation.turns().last().unwrap();
    assert_eq!(turn.source, Source::User);
    let labels: Vec<&str> = turn.steps.iter().map(|s| s.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Look at the open windows",
            &format!("Snap window {files} left")
        ]
    );
    assert!(turn.steps.iter().all(|s| s.status == StepStatus::Done));
    assert!(turn.is_settled());
    assert_eq!(turn.reply(), "Files is on the left.");
}

#[test]
fn a_missing_model_is_downloaded_first() {
    let mut desktop = Headless::new("hi");
    let mut server = Scripted::new([Err(ServerError::Missing), Ok(says("Hello."))]);
    let answer = model::converse(&config(), "hi", &mut server, &mut desktop);
    assert_eq!(answer, Ok("Hello.".into()));
    assert_eq!(server.pulled, ["qwen3:4b-instruct"]);
    assert!(
        desktop
            .working
            .contains(&"Downloading qwen3:4b-instruct… 50%".to_owned())
    );
    // Only once: a server that still lacks it after the download says so.
    let mut server = Scripted::new([Err(ServerError::Missing), Err(ServerError::Missing)]);
    let answer = model::converse(&config(), "hi", &mut server, &mut Headless::new("hi"));
    assert_eq!(
        answer,
        Err("http://localhost:11434 has no model called qwen3:4b-instruct".into())
    );
}

#[test]
fn a_step_the_person_refuses_is_not_run_and_the_model_hears_so() {
    let mut desktop = Headless::new("dark theme please");
    desktop.allow = false;
    let mut server = Scripted::new([
        Ok(calls(&[(
            "change_setting",
            json!({"key": "appearance.scheme", "value": "dark"}),
        )])),
        Ok(says("I didn't change it.")),
    ]);
    let answer = model::converse(&config(), "dark theme please", &mut server, &mut desktop);
    assert_eq!(answer, Ok("I didn't change it.".into()));
    assert_eq!(desktop.ran.len(), 0);
    let told = &server.sent[1][2]["content"];
    assert!(told.as_str().unwrap().contains("did not allow"), "{told}");
    let turn = desktop.shell.conversation.turns().last().unwrap();
    assert!(matches!(turn.steps[0].status, StepStatus::Failed(_)));
}

#[test]
fn bad_calls_go_back_to_the_model_as_errors() {
    let mut desktop = Headless::new("snap it");
    let mut server = Scripted::new([
        Ok(calls(&[(
            "snap_window",
            json!({"zone": "sideways", "window": 1}),
        )])),
        Ok(says("Sorry.")),
    ]);
    model::converse(&config(), "snap it", &mut server, &mut desktop).unwrap();
    let told = server.sent[1][2]["content"].as_str().unwrap();
    assert!(told.starts_with("Error: snap_window"), "{told}");
    assert_eq!(desktop.ran.len(), 0);
}

#[test]
fn a_model_that_loops_is_stopped() {
    let mut desktop = Headless::new("loop");
    let mut server =
        Scripted::new((0..=model::MAX_CALLS).map(|_| Ok(calls(&[("get_desktop", json!({}))]))));
    let answer = model::converse(&config(), "loop", &mut server, &mut desktop);
    assert!(answer.unwrap_err().starts_with("Stopped after"));
    assert_eq!(desktop.ran.len(), model::MAX_CALLS);
}
