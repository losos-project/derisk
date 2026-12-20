use std::sync::{Arc, Mutex};

use derisk_agent::skydive::{
    DesktopClient, LoopConfig, LoopOutcome, Observation, ScreenshotFrame, SkydiveEvent,
    SkydiveRunner, SkydiveStep, VlmClient,
};
use derisk_skydive::{OverlayPrimitive, PromptSource, Rgba, SkydiveMode};
use serde_json::{Value, json};

#[derive(Default)]
struct FakeState {
    actions: Mutex<Vec<String>>,
    events: Mutex<Vec<SkydiveEvent>>,
}

#[derive(Clone, Default)]
struct FakeDesktop(Arc<FakeState>);

impl FakeDesktop {
    fn push_event(&self, event: SkydiveEvent) {
        self.0.events.lock().unwrap().push(event);
    }
    fn record(&self, label: impl Into<String>) {
        self.0.actions.lock().unwrap().push(label.into());
    }
    fn actions(&self) -> Vec<String> {
        self.0.actions.lock().unwrap().clone()
    }
}

impl DesktopClient for FakeDesktop {
    fn skydive_start(&self, mode: SkydiveMode) -> Result<(), String> {
        self.record(format!("start:{mode:?}"));
        Ok(())
    }
    fn skydive_stop(&self) -> Result<(), String> {
        self.record("stop");
        Ok(())
    }
    fn overlay_set(&self, p: Vec<OverlayPrimitive>) -> Result<(), String> {
        self.record(format!("overlay_set:{}", p.len()));
        Ok(())
    }
    fn overlay_clear(&self) -> Result<(), String> {
        self.record("overlay_clear");
        Ok(())
    }
    fn screenshot_clean(&self) -> Result<ScreenshotFrame, String> {
        Ok(ScreenshotFrame {
            width: 1280,
            height: 800,
            png_base64: "AA==".into(),
        })
    }
    fn tree(&self) -> Result<Value, String> {
        Ok(json!({"nodes": []}))
    }
    fn input(&self, _: Vec<Value>) -> Result<(), String> {
        self.record("input");
        Ok(())
    }
    fn act(&self, _: u64, _: &str, _: Option<&str>) -> Result<(), String> {
        self.record("act");
        Ok(())
    }
    fn poll_events(&self) -> Vec<SkydiveEvent> {
        std::mem::take(&mut *self.0.events.lock().unwrap())
    }
}

struct FnVlm<F>(F);
impl<F: Fn(&Observation) -> Result<Vec<SkydiveStep>, String>> VlmClient for FnVlm<F> {
    fn next_steps(&self, obs: &Observation) -> Result<Vec<SkydiveStep>, String> {
        (self.0)(obs)
    }
}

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
    let mut runner = SkydiveRunner::new(desktop.clone(), vlm, cfg);
    assert_eq!(
        runner.run("Help me save").unwrap(),
        LoopOutcome::Completed {
            summary: "Guided to Save".into(),
            steps: 1
        }
    );
    let actions = desktop.actions();
    assert!(!actions.iter().any(|a| a == "input" || a == "act"));
    assert!(
        actions
            .iter()
            .filter(|a| a.starts_with("overlay_set"))
            .count()
            >= 3
    );
}

#[test]
fn user_prompt_interrupts_in_flight_step_and_switches_goal() {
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
    let mut runner = SkydiveRunner::new(desktop.clone(), vlm, LoopConfig::default());
    assert_eq!(
        runner.run("Old goal").unwrap(),
        LoopOutcome::Completed {
            summary: "Switched cleanly".into(),
            steps: 2
        }
    );
    assert_eq!(*goals.lock().unwrap(), vec!["Old goal", "New goal"]);
    assert!(!desktop.actions().iter().any(|a| a == "input"));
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
    let mut runner = SkydiveRunner::new(desktop.clone(), vlm, LoopConfig::default());
    assert_eq!(
        runner.run("Do something").unwrap(),
        LoopOutcome::Stopped {
            reason: "double_esc".into(),
            steps: 0
        }
    );
    assert!(!desktop.actions().iter().any(|a| a == "input"));
}
