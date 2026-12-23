mod common;

use std::sync::{Arc, Mutex};

use common::{FakeDesktop, FnVlm};
use derisk_agent::skydive::{
    LoopConfig, LoopOutcome, Observation, SkydiveEvent, SkydiveRunner, SkydiveStep,
};
use derisk_skydive::{OverlayPrimitive, PromptSource, Rgba, SkydiveMode};

#[test]
fn guide_mode_blocks_input_and_act_and_only_draws_annotations() {
    let desktop = FakeDesktop::default();
    let vlm = FnVlm(|_: &Observation| {
        Ok(vec![
            SkydiveStep::Click {
                x: 400,
                y: 300,
                button: None,
                note: Some("Click Save".into()),
            },
            SkydiveStep::Act {
                element: 9,
                action: "click".into(),
                value: None,
                note: None,
            },
            SkydiveStep::OverlaySet {
                primitives: vec![OverlayPrimitive::Circle {
                    x: 400.0,
                    y: 300.0,
                    radius: 18.0,
                    color: Some(Rgba::accent()),
                    label: None,
                }],
                status: None,
            },
            SkydiveStep::Done {
                summary: "Guided to Save".into(),
                card: None,
            },
        ])
    });
    let cfg = LoopConfig {
        mode: SkydiveMode::Guide,
        ..LoopConfig::default()
    };
    let mut runner = SkydiveRunner::new(&desktop, vlm, cfg);
    assert_eq!(
        runner.run("Help me save").unwrap(),
        LoopOutcome::Completed {
            summary: "Guided to Save".into(),
            steps: 1
        }
    );
    let actions = desktop.actions();
    assert!(!actions.iter().any(|a| a == "click" || a == "act"));
    assert!(
        actions
            .iter()
            .filter(|a| a.starts_with("overlay_set"))
            .count()
            >= 3
    );
}

#[test]
fn what_the_person_adds_interrupts_the_step_in_flight() {
    let desktop = FakeDesktop::default();
    let d2 = desktop.clone();
    let goals = Arc::new(Mutex::new(Vec::<String>::new()));
    let g2 = Arc::clone(&goals);
    let vlm = FnVlm(move |obs: &Observation| {
        g2.lock().unwrap().push(obs.goal.clone());
        if obs.goal == "Old goal" {
            d2.push_event(SkydiveEvent::UserPrompt {
                text: "New goal".into(),
                source: PromptSource::Text,
            });
            Ok(vec![SkydiveStep::Click {
                x: 10,
                y: 10,
                button: None,
                note: None,
            }])
        } else {
            Ok(vec![SkydiveStep::Done {
                summary: "Switched cleanly".into(),
                card: None,
            }])
        }
    });
    let mut runner = SkydiveRunner::new(&desktop, vlm, LoopConfig::default());
    assert_eq!(
        runner.run("Old goal").unwrap(),
        LoopOutcome::Completed {
            summary: "Switched cleanly".into(),
            steps: 2
        }
    );
    assert_eq!(
        *goals.lock().unwrap(),
        vec!["Old goal", "Old goal\nThe person then said: New goal"]
    );
    assert!(!desktop.actions().iter().any(|a| a == "click"));
}

#[test]
fn skydive_stopped_event_halts_loop_immediately() {
    let desktop = FakeDesktop::default();
    let d2 = desktop.clone();
    let vlm = FnVlm(move |_: &Observation| {
        d2.push_event(SkydiveEvent::Stopped {
            reason: "double_esc".into(),
        });
        Ok(vec![SkydiveStep::Click {
            x: 50,
            y: 50,
            button: None,
            note: None,
        }])
    });
    let mut runner = SkydiveRunner::new(&desktop, vlm, LoopConfig::default());
    assert_eq!(
        runner.run("Do something").unwrap(),
        LoopOutcome::Stopped {
            reason: "double_esc".into(),
            steps: 0
        }
    );
    assert!(!desktop.actions().iter().any(|a| a == "click"));
}
