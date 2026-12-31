//! The person comes first: they take over, are asked, and stop it.

mod common;

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use common::{FakeDesktop, FnVlm};
use derisk_agent_enhanced_assistance::{
    EnhancedAssistanceEvent, EnhancedAssistanceRunner, EnhancedAssistanceStep, LoopConfig,
    LoopOutcome, Observation, Thought, VlmClient,
};
use derisk_enhanced_assistance::{ActionSpeed, PromptSource};
use serde_json::{Value, json};

fn steps(steps: Value) -> Result<Vec<EnhancedAssistanceStep>, String> {
    serde_json::from_value(steps).map_err(|e| e.to_string())
}

fn button(name: &str) -> Value {
    json!({"id": 7, "role": "button", "name": name, "center": [50, 50],
           "bounds": {"x": 0, "y": 0, "w": 100, "h": 100}})
}

fn press() -> Value {
    json!({"step": "act", "element": 7, "action": "click"})
}

fn fast() -> LoopConfig {
    LoopConfig {
        speed: ActionSpeed::Fast,
        ..LoopConfig::default()
    }
}

/// Runs a goal on `desktop` whose replies are `first` and then "done". Gives
/// the history the model saw at the end.
fn run(desktop: &FakeDesktop, first: &Value) -> Vec<String> {
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let (looks, history) = (AtomicUsize::new(0), Arc::clone(&seen));
    let vlm = FnVlm(move |obs: &Observation| {
        history.lock().unwrap().clone_from(&obs.history);
        if looks.fetch_add(1, Ordering::SeqCst) == 0 {
            steps(first.clone())
        } else {
            steps(json!([{"step": "done", "summary": "ok"}]))
        }
    });
    let outcome = EnhancedAssistanceRunner::new(desktop, vlm, fast())
        .run("Goal")
        .unwrap();
    assert!(matches!(outcome, LoopOutcome::Completed { .. }));
    seen.lock().unwrap().clone()
}

#[test]
fn it_asks_before_it_sends_and_does_as_told() {
    for allowed in [true, false] {
        let desktop = FakeDesktop::default();
        desktop.0.elements.lock().unwrap().push(button("Send"));
        *desktop.0.answer.lock().unwrap() = Some(allowed);
        let history = run(&desktop, &json!([press()]));
        let actions = desktop.actions();
        assert!(actions.contains(&"review:Press “Send”?".to_owned()));
        assert_eq!(actions.contains(&"act".to_owned()), allowed);
        assert_eq!(history[0].contains("did not allow"), !allowed);
    }
}

/// A model on another computer.
struct Remote<V>(V);

impl<V: VlmClient> VlmClient for Remote<V> {
    fn is_remote(&self) -> bool {
        true
    }
    fn think(&self, seen: &Observation) -> Thought {
        assert!(seen.tree_summary.contains("button \"•\""));
        self.0.think(seen)
    }
}

#[test]
fn a_model_elsewhere_hears_no_secrets_and_the_person_is_asked_with_the_whole_name() {
    let desktop = FakeDesktop::default();
    desktop.0.elements.lock().unwrap().push(button("Send"));
    *desktop.0.answer.lock().unwrap() = Some(true);
    let vlm = Remote(FnVlm(|obs: &Observation| {
        steps(if obs.history.is_empty() {
            json!([press()])
        } else {
            json!([{"step": "done", "summary": "ok"}])
        })
    }));
    let mut runner = EnhancedAssistanceRunner::new(&desktop, vlm, fast());
    runner.run("Goal").unwrap();
    let actions = desktop.actions();
    assert!(actions.contains(&"review:Press “Send”?".to_owned()));
    assert!(actions.contains(&"act".to_owned()));
}

#[test]
fn it_waits_while_the_person_uses_the_computer_and_looks_again_if_that_changed_things() {
    for (after, acts) in [("Files", true), ("Trash", false)] {
        let desktop = FakeDesktop::default();
        desktop.0.elements.lock().unwrap().push(button("Files"));
        let person = desktop.clone();
        let vlm = FnVlm(move |obs: &Observation| {
            if !obs.history.is_empty() {
                return steps(json!([{"step": "done", "summary": "ok"}]));
            }
            person.push_event(EnhancedAssistanceEvent::Paused { paused: true });
            let person = person.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(200));
                assert!(!person.actions().contains(&"act".to_owned()));
                *person.0.elements.lock().unwrap() = vec![button(after)];
                person.push_event(EnhancedAssistanceEvent::Paused { paused: false });
            });
            steps(json!([press()]))
        });
        EnhancedAssistanceRunner::new(&desktop, vlm, fast())
            .run("Goal")
            .unwrap();
        let actions = desktop.actions();
        assert!(actions.contains(&"status:Paused while you use the computer".to_owned()));
        assert_eq!(actions.contains(&"act".to_owned()), acts, "{after}");
    }
}

#[test]
fn text_is_typed_at_the_chosen_speed() {
    let typed = |speed| {
        let desktop = FakeDesktop::default();
        let vlm = FnVlm(|_: &Observation| {
            steps(json!([{"step": "type", "text": "Hello"}, {"step": "done", "summary": "ok"}]))
        });
        let config = LoopConfig { speed, ..fast() };
        EnhancedAssistanceRunner::new(&desktop, vlm, config)
            .run("Goal")
            .unwrap();
        let actions = desktop.actions();
        let typed = actions.iter().filter_map(|a| a.strip_prefix("type:"));
        typed.map(str::to_owned).collect::<Vec<_>>()
    };
    assert_eq!(typed(ActionSpeed::Fast), ["Hello"]);
    assert_eq!(typed(ActionSpeed::Balanced), ["Hel", "lo"]);
}

#[test]
fn a_word_to_stop_is_obeyed_without_the_model() {
    let desktop = FakeDesktop::default();
    let person = desktop.clone();
    let vlm = FnVlm(move |_: &Observation| {
        person.push_event(EnhancedAssistanceEvent::UserPrompt {
            text: "Stop.".into(),
            source: PromptSource::Voice,
        });
        steps(json!([{"step": "click", "x": 1, "y": 1}]))
    });
    let mut runner = EnhancedAssistanceRunner::new(&desktop, vlm, fast());
    let outcome = runner.run("Goal").unwrap();
    assert!(matches!(outcome, LoopOutcome::Stopped { .. }));
    assert!(!desktop.actions().contains(&"click".to_owned()));
}
