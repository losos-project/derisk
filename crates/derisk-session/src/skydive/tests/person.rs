//! What the person decides reaches the agent, and lasts.

use derisk_settings_model::{ActionSpeed, Settings};
use derisk_shell::effects::SettingsWatch;
use derisk_skydive::PillPlace;

use super::*;

#[test]
fn it_may_not_type_while_the_person_does() {
    let mut session = skydiving();
    let agent = Agent::new(1);
    agent.subscribe(&mut session);
    session.skydive_taken_over(true);
    let refused = Err(Session::TAKEN_OVER.to_owned());
    assert_eq!(agent.types(&mut session), refused);
    assert_eq!(agent.subscribe(&mut session)["paused"], true);
    session.skydive_taken_over(false);
    assert!(agent.types(&mut session).is_ok());
    let told = |paused| json!({"event": "skydive_paused", "paused": paused});
    assert_eq!(agent.heard(), [told(true), told(false)]);
}

#[test]
fn a_question_is_answered_once_and_can_be_taken_back() {
    let mut session = skydiving();
    let agent = Agent::new(1);
    agent.subscribe(&mut session);
    let ask = |session: &mut Session, what: Value| {
        let question = json!({"method": "skydive_review", "what": what});
        agent.ask(session, &question).expect("it may ask");
    };
    ask(&mut session, json!("Press “Send”?"));
    let review = session.skydive.state.review.as_deref();
    assert_eq!(review, Some("Press “Send”?"));
    for _ in 0..2 {
        session.skydive_action(SkydiveAction::Review { allowed: true });
    }
    assert_eq!(session.skydive.state.review, None);
    let yes = json!({"event": "skydive_reviewed", "allowed": true});
    assert_eq!(agent.heard(), [yes]);

    ask(&mut session, json!("Delete it?"));
    ask(&mut session, Value::Null);
    session.skydive_action(SkydiveAction::Review { allowed: true });
    assert!(agent.heard().is_empty(), "nothing is asked any more");
}

#[test]
fn settings_reach_the_agent_and_a_dragged_pill_stays_where_it_is() {
    let name = format!("derisk-skydive-{}.conf", std::process::id());
    let path = std::env::temp_dir().join(name);
    let mut settings = Settings::default();
    settings.skydive.speed = ActionSpeed::Deliberate;
    settings.skydive.instructions = "Use Danube".to_owned();
    settings.skydive.shortcut = None;
    settings.save(&path).expect("saved");

    let mut session = skydiving();
    session.settings = SettingsWatch::new(Some(path.clone()));
    let agent = Agent::new(1);
    agent.subscribe(&mut session);
    session.skydive_configure(&settings.skydive);
    let hotkey = session.take_commands().into_iter().find_map(|c| match c {
        Command::SetSkydiveHotkey(hotkey) => Some(hotkey),
        _ => None,
    });
    assert_eq!(hotkey, Some(None), "it was turned off");
    let event = json!({
        "event": "skydive_settings", "speed": "deliberate", "instructions": "Use Danube",
    });
    assert_eq!(agent.heard(), [event]);
    assert_eq!(agent.subscribe(&mut session)["speed"], "deliberate");

    let place = PillPlace { x: 10, y: 20 };
    session.skydive_action(SkydiveAction::DropPill(place));
    assert_eq!(session.skydive.state.pill, Some(place));
    let (kept, _) = Settings::load(&path).expect("a settings file");
    assert_eq!(kept.skydive.pill, Some(place));
    assert_eq!(kept.skydive.instructions, "Use Danube");
    std::fs::remove_file(&path).expect("it was there");
}

/// How often the compositor was told to stop Skydive.
fn stops(session: &mut Session) -> usize {
    let stop = |c: &&Command| matches!(c, Command::StopSkydive(_));
    session.take_commands().iter().filter(stop).count()
}

#[test]
fn locking_the_screen_ends_it_and_its_microphone() {
    let locks: [fn(&mut Session); 2] = [Session::lock_now, |s| s.session_locked(true)];
    for lock in locks {
        let mut session = skydiving();
        let agent = Agent::new(1);
        agent.subscribe(&mut session);
        session.skydive_action(SkydiveAction::ToggleMic);
        lock(&mut session);
        assert_eq!(stops(&mut session), 1);
        assert_eq!(agent.types(&mut session), Err(Session::STOPPED.to_owned()));
        session.skydive_stopped(StopReason::Api);
        assert!(!session.skydive.state.mic_listening);

        session.skydive_started();
        assert_eq!(stops(&mut session), 1, "the shortcut opens nothing");
        assert!(!session.skydive.state.active);
        session.skydive_stopped(StopReason::Api);
        lock(&mut session);
        assert_eq!(stops(&mut session), 0, "it was not running");
    }
}
