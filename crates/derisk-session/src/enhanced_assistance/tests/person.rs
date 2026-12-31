//! What the person decides reaches the agent, and lasts.

use derisk_enhanced_assistance::PillPlace;
use derisk_settings_model::{ActionSpeed, Settings};
use derisk_shell::effects::SettingsWatch;

use super::*;

#[test]
fn it_may_not_type_while_the_person_does() {
    let mut session = skydiving();
    let agent = Agent::new(1);
    agent.subscribe(&mut session);
    session.enhanced_assistance_taken_over(true);
    let refused = Err(Session::TAKEN_OVER.to_owned());
    assert_eq!(agent.types(&mut session), refused);
    assert_eq!(agent.subscribe(&mut session)["paused"], true);
    session.enhanced_assistance_taken_over(false);
    assert!(agent.types(&mut session).is_ok());
    let told = |paused| json!({"event": "enhanced_assistance_paused", "paused": paused});
    assert_eq!(agent.heard(), [told(true), told(false)]);
}

#[test]
fn a_question_is_answered_once_and_can_be_taken_back() {
    let mut session = skydiving();
    let agent = Agent::new(1);
    agent.subscribe(&mut session);
    let ask = |session: &mut Session, what: Value| {
        let question = json!({"method": "enhanced_assistance_review", "what": what});
        agent.ask(session, &question).expect("it may ask");
    };
    ask(&mut session, json!("Press “Send”?"));
    let review = session.enhanced_assistance.state.review.as_deref();
    assert_eq!(review, Some("Press “Send”?"));
    for _ in 0..2 {
        session.enhanced_assistance_action(EnhancedAssistanceAction::Review { allowed: true });
    }
    assert_eq!(session.enhanced_assistance.state.review, None);
    let yes = json!({"event": "enhanced_assistance_reviewed", "allowed": true});
    assert_eq!(agent.heard(), [yes]);

    ask(&mut session, json!("Delete it?"));
    ask(&mut session, Value::Null);
    session.enhanced_assistance_action(EnhancedAssistanceAction::Review { allowed: true });
    assert!(agent.heard().is_empty(), "nothing is asked any more");
}

#[test]
fn settings_reach_the_agent_and_a_dragged_pill_stays_where_it_is() {
    let name = format!("derisk-enhanced-assistance-{}.conf", std::process::id());
    let path = std::env::temp_dir().join(name);
    let mut settings = Settings::default();
    settings.enhanced_assistance.speed = ActionSpeed::Deliberate;
    settings.enhanced_assistance.instructions = "Use Danube".to_owned();
    settings.enhanced_assistance.shortcut = None;
    settings.save(&path).expect("saved");

    let mut session = skydiving();
    session.settings = SettingsWatch::new(Some(path.clone()));
    let agent = Agent::new(1);
    agent.subscribe(&mut session);
    session.enhanced_assistance_configure(&settings.enhanced_assistance);
    let hotkey = session.take_commands().into_iter().find_map(|c| match c {
        Command::SetEnhancedAssistanceHotkey(hotkey) => Some(hotkey),
        _ => None,
    });
    assert_eq!(hotkey, Some(None), "it was turned off");
    let event = json!({
        "event": "enhanced_assistance_settings", "speed": "deliberate", "instructions": "Use Danube",
    });
    assert_eq!(agent.heard(), [event]);
    assert_eq!(agent.subscribe(&mut session)["speed"], "deliberate");

    let place = PillPlace { x: 10, y: 20 };
    session.enhanced_assistance_action(EnhancedAssistanceAction::DropPill(place));
    assert_eq!(session.enhanced_assistance.state.pill, Some(place));
    let (kept, _) = Settings::load(&path).expect("a settings file");
    assert_eq!(kept.enhanced_assistance.pill, Some(place));
    assert_eq!(kept.enhanced_assistance.instructions, "Use Danube");
    std::fs::remove_file(&path).expect("it was there");
}

/// How often the compositor was told to stop Enhanced Assistance.
fn stops(session: &mut Session) -> usize {
    let stop = |c: &&Command| matches!(c, Command::StopEnhancedAssistance(_));
    session.take_commands().iter().filter(stop).count()
}

#[test]
fn locking_the_screen_ends_it_and_its_microphone() {
    let locks: [fn(&mut Session); 2] = [Session::lock_now, |s| s.session_locked(true)];
    for lock in locks {
        let mut session = skydiving();
        let agent = Agent::new(1);
        agent.subscribe(&mut session);
        session.enhanced_assistance_action(EnhancedAssistanceAction::ToggleMic);
        lock(&mut session);
        assert_eq!(stops(&mut session), 1);
        assert_eq!(agent.types(&mut session), Err(Session::STOPPED.to_owned()));
        session.enhanced_assistance_stopped(StopReason::Api);
        assert!(!session.enhanced_assistance.state.mic_listening);

        session.enhanced_assistance_started();
        assert_eq!(stops(&mut session), 1, "the shortcut opens nothing");
        assert!(!session.enhanced_assistance.state.active);
        session.enhanced_assistance_stopped(StopReason::Api);
        lock(&mut session);
        assert_eq!(stops(&mut session), 0, "it was not running");
    }
}
