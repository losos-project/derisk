//! A desktop and a model that only say what they were asked.

use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::Duration,
};

use derisk_agent_enhanced_assistance::{
    DesktopClient, DesktopError, EnhancedAssistanceEvent, EnhancedAssistanceStep, Observation,
    ScreenshotFrame, Thought, VlmClient,
};
use derisk_enhanced_assistance::OverlayPrimitive;
use serde_json::{Value, json};

#[derive(Default)]
pub struct FakeState {
    pub actions: Mutex<Vec<String>>,
    pub events: Mutex<VecDeque<EnhancedAssistanceEvent>>,
    /// What the person answers when they are asked.
    pub answer: Mutex<Option<bool>>,
    /// The elements on the screen.
    pub elements: Mutex<Vec<Value>>,
}

#[derive(Clone, Default)]
pub struct FakeDesktop(pub Arc<FakeState>);

impl FakeDesktop {
    pub fn push_event(&self, event: EnhancedAssistanceEvent) {
        self.0.events.lock().unwrap().push_back(event);
    }
    fn record(&self, label: impl Into<String>) {
        self.0.actions.lock().unwrap().push(label.into());
    }
    pub fn actions(&self) -> Vec<String> {
        self.0.actions.lock().unwrap().clone()
    }
}

impl DesktopClient for FakeDesktop {
    fn status(&self, text: &str, _: Option<bool>) -> Result<(), DesktopError> {
        self.record(format!("status:{text}"));
        Ok(())
    }
    fn overlay_set(&self, p: Vec<OverlayPrimitive>) -> Result<(), DesktopError> {
        self.record(format!("overlay_set:{}", p.len()));
        Ok(())
    }
    fn overlay_clear(&self) -> Result<(), DesktopError> {
        self.record("overlay_clear");
        Ok(())
    }
    fn screenshot_clean(&self, _: u32) -> Result<ScreenshotFrame, DesktopError> {
        Ok(ScreenshotFrame {
            width: 1280,
            height: 800,
            png_base64: "AA==".into(),
        })
    }
    fn tree(&self, leave: bool) -> Result<Value, DesktopError> {
        let mut elements = self.0.elements.lock().unwrap().clone();
        for element in elements.iter_mut().filter(|_| leave) {
            element["name"] = json!("•");
        }
        Ok(json!({"elements": elements}))
    }
    fn input(&self, events: Vec<Value>) -> Result<(), DesktopError> {
        for event in events {
            match event["type"].as_str() {
                Some("move") => {}
                Some("text") => self.record(format!("type:{}", event["text"].as_str().unwrap())),
                Some(other) => self.record(other),
                None => panic!("{event}"),
            }
        }
        Ok(())
    }
    fn act(&self, _: u64, _: &str, _: Option<&str>) -> Result<(), DesktopError> {
        self.record("act");
        Ok(())
    }
    fn review(&self, what: Option<&str>) -> Result<(), DesktopError> {
        self.record(format!("review:{}", what.unwrap_or_default()));
        if let Some(allowed) = *self.0.answer.lock().unwrap() {
            self.push_event(EnhancedAssistanceEvent::Reviewed { allowed });
        }
        Ok(())
    }
    fn stop(&self) -> Result<(), DesktopError> {
        let reason = "api".to_owned();
        self.push_event(EnhancedAssistanceEvent::Stopped { reason });
        Ok(())
    }
    fn next_event(&self, _: Duration) -> Option<EnhancedAssistanceEvent> {
        self.0.events.lock().unwrap().pop_front()
    }
}

/// A model that is a function.
pub struct FnVlm<F>(pub F);
impl<F: Fn(&Observation) -> Result<Vec<EnhancedAssistanceStep>, String>> VlmClient for FnVlm<F> {
    fn is_remote(&self) -> bool {
        false
    }
    fn think(&self, seen: &Observation) -> Thought {
        (self.0)(seen).into()
    }
}
