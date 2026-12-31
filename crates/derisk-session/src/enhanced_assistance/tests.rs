//! What Enhanced Assistance's agent may do in a whole session, and when.

mod person;

use std::sync::mpsc;

use derisk_enhanced_assistance::PromptSource;
use mcsapi_compositor::Shell as _;
use serde_json::{Value, json};

use super::*;
use crate::Options;

/// One agent's connection to a session without a compositor.
struct Agent {
    conn: u64,
    events: (mpsc::Sender<String>, mpsc::Receiver<String>),
}

impl Agent {
    fn new(conn: u64) -> Self {
        let events = mpsc::channel();
        Self { conn, events }
    }

    fn ask(&self, session: &mut Session, request: &Value) -> Result<Value, String> {
        let (reply, replies) = mpsc::channel();
        session.agent_line(self.conn, &request.to_string(), reply, &self.events.0);
        let reply: Value = serde_json::from_str(&replies.recv().expect("a reply")).expect("JSON");
        match reply["error"].as_str() {
            Some(error) => Err(error.to_owned()),
            None => Ok(reply["result"].clone()),
        }
    }

    fn subscribe(&self, session: &mut Session) -> Value {
        self.ask(session, &json!({"method": "enhanced_assistance_subscribe"}))
            .expect("anyone may")
    }

    fn types(&self, session: &mut Session) -> Result<Value, String> {
        let events = json!([{"type": "text", "text": "a"}]);
        self.ask(session, &json!({"method": "input", "events": events}))
    }

    fn heard(&self) -> Vec<Value> {
        let lines = self.events.1.try_iter();
        lines
            .map(|line| serde_json::from_str(&line).expect("JSON"))
            .collect()
    }
}

/// A session where Enhanced Assistance runs. It has no socket, so no agent of its own.
fn skydiving() -> Session {
    let mut session = Session::new(&Options {
        size: (1280, 800),
        ..Options::default()
    });
    session.enhanced_assistance_started();
    session.take_commands();
    session
}

#[test]
fn stop_cuts_the_agent_off_at_once_and_for_good() {
    let mut session = skydiving();
    let (agent, other) = (Agent::new(1), Agent::new(2));
    agent.subscribe(&mut session);
    assert_eq!(agent.types(&mut session), Ok(json!({"queued": 1})));

    session.enhanced_assistance_action(EnhancedAssistanceAction::Stop);
    let refused = Err(Session::STOPPED.to_owned());
    assert_eq!(
        agent.types(&mut session),
        refused,
        "before it is carried out"
    );
    session.enhanced_assistance_stopped(StopReason::StopButton);
    assert_eq!(agent.types(&mut session), refused);
    let draws = json!({"method": "overlay_set", "primitives": []});
    assert_eq!(agent.ask(&mut session, &draws), refused);
    assert_eq!(
        agent.heard(),
        [json!({"event": "enhanced_assistance_stopped", "reason": "stop_button"})]
    );
    assert!(
        other.types(&mut session).is_ok(),
        "others are not Enhanced Assistance"
    );

    session.enhanced_assistance_started();
    assert_eq!(
        agent.types(&mut session),
        refused,
        "what was stopped stays so"
    );
    agent.subscribe(&mut session);
    assert!(agent.types(&mut session).is_ok());
}

#[test]
fn guide_mode_lets_nobody_type() {
    let mut session = skydiving();
    let (agent, other) = (Agent::new(1), Agent::new(2));
    agent.subscribe(&mut session);
    session.enhanced_assistance_action(EnhancedAssistanceAction::SetMode(
        EnhancedAssistanceMode::Guide,
    ));
    assert!(agent.types(&mut session).is_err());
    assert!(other.types(&mut session).is_err());
    assert_eq!(
        agent.heard(),
        [json!({"event": "enhanced_assistance_mode_changed", "mode": "guide"})]
    );
    assert!(other.heard().is_empty(), "what is asked is for the agent");
}

#[test]
fn what_is_asked_before_the_agent_is_there_waits_for_it() {
    let mut session = skydiving();
    let source = PromptSource::Text;
    let text = "Open Files".to_owned();
    session.enhanced_assistance_action(EnhancedAssistanceAction::SubmitPrompt { text, source });
    let agent = Agent::new(1);
    let asked = enhanced_assistance_user_prompt_event("Open Files", source);
    assert_eq!(agent.subscribe(&mut session)["asked"], asked);
    assert_eq!(agent.subscribe(&mut session)["asked"], Value::Null, "once");
}

#[test]
fn the_microphone_button_tells_the_agent_which_can_turn_it_off() {
    let mut session = skydiving();
    let agent = Agent::new(1);
    agent.subscribe(&mut session);
    session.enhanced_assistance_action(EnhancedAssistanceAction::ToggleMic);
    assert!(session.enhanced_assistance.state.mic_listening);
    assert_eq!(
        agent.heard(),
        [json!({"event": "enhanced_assistance_microphone", "listening": true})]
    );
    let status = json!({"method": "enhanced_assistance_status", "text": "No microphone", "listening": false});
    agent.ask(&mut session, &status).expect("it may");
    assert!(!session.enhanced_assistance.state.mic_listening);
    assert_eq!(session.enhanced_assistance.state.status, "No microphone");
}

#[test]
fn the_pill_follows_the_output() {
    let mut session = skydiving();
    session.set_output((1920, 1080));
    let mut regions = session.take_commands().into_iter().rev();
    let last = regions.find_map(|command| match command {
        Command::SetEnhancedAssistanceHitRegions(regions) => regions.first().copied(),
        _ => None,
    });
    assert_eq!(
        last,
        Some(Geometry::new((680, 1008).into(), (560, 52).into()))
    );
}
