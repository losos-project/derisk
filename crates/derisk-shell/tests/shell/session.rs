//! Ending the session and restarting units, which need a reason or a yes.

use derisk_actions::{
    action::{Action, Effect},
    systemd::SessionOp,
};
use derisk_shell::shell::Error;

use super::desktop;

#[test]
fn destructive_session_ops_need_confirmation() {
    let mut shell = desktop();
    assert_eq!(
        shell.apply(Action::Session {
            op: SessionOp::Reboot,
            confirmed: false
        }),
        Err(Error::NeedsConfirmation(SessionOp::Reboot))
    );
    assert_eq!(
        shell.apply(Action::Session {
            op: SessionOp::Reboot,
            confirmed: true
        }),
        Ok(vec![Effect::Session {
            op: SessionOp::Reboot
        }])
    );
    assert_eq!(
        shell.apply(Action::Session {
            op: SessionOp::Lock,
            confirmed: false
        }),
        Ok(vec![Effect::Session {
            op: SessionOp::Lock
        }])
    );
}

#[test]
fn unit_actions_only_touch_failed_units() {
    let mut shell = desktop();
    assert!(
        shell
            .apply(Action::RestartUnit {
                unit: "sshd.service".into()
            })
            .is_err()
    );
    shell.failed_units = vec!["foo.service".into()];
    assert_eq!(
        shell.apply(Action::RestartUnit {
            unit: "foo.service".into()
        }),
        Ok(vec![Effect::RestartUnit {
            unit: "foo.service".into()
        }])
    );
}

#[test]
fn session_keys_ask_on_screen_as_the_person() {
    let mut shell = desktop();
    assert_eq!(
        shell
            .apply(Action::ConfirmSession {
                op: SessionOp::PowerOff
            })
            .unwrap(),
        []
    );
    assert_eq!(shell.pending_confirmation(), Some(SessionOp::PowerOff));
    assert!(!shell.confirmation_from_agent());
    assert_eq!(
        shell.apply(Action::Confirm { accept: true }).unwrap(),
        [Effect::Session {
            op: SessionOp::PowerOff
        }]
    );
}
