//! Requests in words: how they are read, and how the conversation shows
//! them.

use derisk::{
    action::Action, assistant, geom::rect, ipc, shell::Shell, snap::SnapZone, systemd::SessionOp,
};

#[test]
fn assistant_understands_compound_requests() {
    assert_eq!(
        assistant::interpret("open firefox and snap it to the left").unwrap(),
        vec![
            Action::Launch {
                app: "firefox".into()
            },
            Action::Snap {
                window: None,
                zone: SnapZone::Left
            },
        ]
    );
    assert_eq!(
        assistant::interpret("Go to workspace 3").unwrap(),
        vec![Action::SwitchWorkspace { workspace: 3 }]
    );
    assert_eq!(
        assistant::interpret("show the overview").unwrap(),
        vec![Action::Overview {
            visible: Some(true)
        }]
    );
    assert!(assistant::interpret("make me a sandwich").is_err());
}

#[test]
fn assistant_never_confirms_destructive_ops_itself() {
    assert_eq!(
        assistant::interpret("shut down").unwrap(),
        vec![Action::Session {
            op: SessionOp::PowerOff,
            confirmed: false
        }]
    );
}

#[test]
fn requests_are_recorded_with_step_progress() {
    use derisk::conversation::{Source, StepStatus};

    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    shell
        .ask("open kitty and snap it left", Source::User, false)
        .into_result()
        .unwrap();
    let turn = shell.conversation.turns().last().unwrap().clone();
    assert_eq!(turn.source, Source::User);
    assert_eq!(turn.steps[0].label, "Open kitty");
    assert_eq!(turn.steps[0].status, StepStatus::Waiting);
    assert_eq!(turn.steps[1].label, "Snap the window left");
    assert_eq!(turn.steps[1].status, StepStatus::Waiting);
    assert!(!turn.is_settled());
    assert!(turn.reply().starts_with("Waiting"));

    // Both finish when kitty's window maps: the launch first, then the snap.
    shell.map_window("kitty", "~");
    let turn = shell.conversation.turns().last().unwrap();
    assert_eq!(turn.steps[0].status, StepStatus::Done);
    assert_eq!(turn.steps[1].status, StepStatus::Done);
    assert_eq!(turn.reply(), "Done.");

    // A failing step stops the rest.
    assert!(
        shell
            .ask("go to workspace 42 and close it", Source::User, false)
            .into_result()
            .is_err()
    );
    let turn = shell.conversation.turns().last().unwrap();
    assert!(matches!(turn.steps[0].status, StepStatus::Failed(_)));
    assert_eq!(turn.steps[1].status, StepStatus::Skipped);
    assert!(
        turn.reply()
            .starts_with("Stopped at \"Go to workspace 42\"")
    );

    // Not understood.
    assert!(
        shell
            .ask("make me a sandwich", Source::User, false)
            .into_result()
            .is_err()
    );
    assert!(shell.conversation.turns().last().unwrap().error.is_some());

    // Destructive operations need the person's confirmation.
    assert!(matches!(
        shell.ask("reboot", Source::User, false).into_result(),
        Err(derisk::shell::Error::NeedsConfirmation(SessionOp::Reboot))
    ));
    assert!(
        shell
            .ask("reboot", Source::User, true)
            .into_result()
            .is_ok()
    );
    assert!(
        shell
            .ask("lock the screen", Source::User, false)
            .into_result()
            .is_ok()
    );
}

#[test]
fn agent_requests_show_in_the_conversation() {
    use derisk::conversation::Source;

    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    ipc::handle_line(&mut shell, r#"{"method":"ask","text":"go to workspace 2"}"#);
    ipc::handle_line(
        &mut shell,
        r#"{"method":"dispatch","actions":[{"action":"switch_workspace","workspace":3}]}"#,
    );
    let (_, effects) = ipc::handle_line(&mut shell, r#"{"method":"ask","text":"shut down"}"#);
    assert!(
        effects.is_empty(),
        "agents still cannot power off unconfirmed"
    );
    let turns: Vec<_> = shell.conversation.turns().collect();
    assert_eq!(turns.len(), 3);
    assert!(turns.iter().all(|t| t.source == Source::Agent));
    assert_eq!(turns[0].request, "go to workspace 2");
    assert_eq!(turns[1].request, "1 action");
    assert_eq!(turns[1].steps[0].label, "Go to workspace 3");
}
