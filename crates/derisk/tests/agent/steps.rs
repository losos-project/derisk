//! A request's steps: their order, and what a failed one leaves behind.

use derisk::{
    action::{Action, Effect},
    geom::rect,
    ipc,
    shell::Shell,
};
use serde_json::json;

#[test]
fn a_failed_step_keeps_the_effects_of_the_steps_before_it() {
    use derisk::conversation::{Source, StepStatus};

    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    // Launching kitty succeeds, then the workspace does not exist: the
    // launch must still happen.
    let outcome = shell.ask("open kitty then go to workspace 42", Source::User, false);
    assert!(outcome.result.is_err());
    assert_eq!(
        outcome.effects,
        [Effect::Launch {
            app: "kitty".into()
        }]
    );
    let turn = shell.conversation.turns().last().unwrap();
    assert_eq!(turn.steps[0].status, StepStatus::Done);
    assert!(matches!(turn.steps[1].status, StepStatus::Failed(_)));

    // Over the agent protocol, the failed request still carries its effects.
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let request = json!({
        "method": "dispatch",
        "actions": [
            {"action": "launch", "app": "kitty"},
            {"action": "switch_workspace", "workspace": 42}
        ]
    });
    let (reply, effects) = ipc::handle_line(&mut shell, &request.to_string());
    assert!(reply.contains("\"ok\":false"), "{reply}");
    assert_eq!(
        effects,
        [Effect::Launch {
            app: "kitty".into()
        }]
    );
}

#[test]
fn deferred_steps_stop_at_the_first_failure() {
    use derisk::conversation::{Source, StepStatus};

    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let outcome = shell.run_recorded(
        "open kitty, move it to workspace 42 and close it",
        Source::User,
        vec![
            Action::Launch {
                app: "kitty".into(),
            },
            Action::MoveToWorkspace {
                window: None,
                workspace: 42,
            },
            Action::Close { window: None },
        ],
    );
    assert!(outcome.result.is_ok());
    let (kitty, effects) = shell.map_window("kitty", "~");
    let turn = shell.conversation.turns().last().unwrap();
    assert!(matches!(turn.steps[1].status, StepStatus::Failed(_)));
    assert_eq!(turn.steps[2].status, StepStatus::Skipped);
    assert!(effects.is_empty(), "the close was skipped: {effects:?}");
    assert!(shell.window_label(kitty).is_some());
}

#[test]
fn steps_finish_in_the_order_they_were_asked_for() {
    use derisk::conversation::{Source, StepStatus};

    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let statuses = |shell: &Shell| -> Vec<StepStatus> {
        let turn = shell.conversation.turns().last().unwrap();
        turn.steps.iter().map(|s| s.status.clone()).collect()
    };
    let effects = shell
        .ask(
            "open files and snap it left, then open editor and snap it right",
            Source::User,
            false,
        )
        .into_result()
        .unwrap();
    // Only the first app starts; the editor waits for Files' window.
    assert_eq!(
        effects,
        vec![Effect::Launch {
            app: "files".into()
        }]
    );
    assert_eq!(statuses(&shell), vec![StepStatus::Waiting; 4]);

    let (_, effects) = shell.map_window("org.derisk.files", "Files");
    assert_eq!(
        effects
            .iter()
            .filter(|e| matches!(e, Effect::Launch { .. }))
            .collect::<Vec<_>>(),
        vec![&Effect::Launch {
            app: "editor".into()
        }]
    );
    assert_eq!(
        statuses(&shell),
        [
            StepStatus::Done,
            StepStatus::Done,
            StepStatus::Waiting,
            StepStatus::Waiting
        ]
    );

    shell.map_window("org.derisk.editor", "Text Editor");
    assert_eq!(statuses(&shell), vec![StepStatus::Done; 4]);
    assert_eq!(shell.conversation.turns().last().unwrap().reply(), "Done.");
}
