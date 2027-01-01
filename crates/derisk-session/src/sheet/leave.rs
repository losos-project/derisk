//! The dialog before logging out, restarting and powering off.

use derisk_actions::systemd::SessionOp;
use derisk_gpui_shell::sheet::Style;
use derisk_words::t;

use super::{Asker, Question};
use crate::Session;

impl Session {
    /// Whether to go on with an operation that loses unsaved work.
    pub(super) fn session_question(&self) -> Option<Question> {
        let agent = self.shell.confirmation_from_agent();
        let (title, button) = match self.shell.pending_confirmation()? {
            SessionOp::Logout if agent => (t!("An agent asked to log out"), t!("Log out")),
            SessionOp::Logout => (t!("Do you want to log out?"), t!("Log out")),
            SessionOp::Reboot if agent => {
                (t!("An agent asked to restart the computer"), t!("Restart"))
            }
            SessionOp::Reboot => (t!("Do you want to restart the computer?"), t!("Restart")),
            SessionOp::PowerOff if agent => (
                t!("An agent asked to power off the computer"),
                t!("Power off"),
            ),
            SessionOp::PowerOff => (
                t!("Do you want to power off the computer?"),
                t!("Power off"),
            ),
            SessionOp::Lock | SessionOp::SwitchUser | SessionOp::Suspend | SessionOp::Hibernate => {
                (t!("Do you want to change the session?"), t!("Continue"))
            }
        };
        let mut question = Question::accept(Asker::Session, title, button);
        question.sheet.style = Style::Card;
        question.sheet.width = 574.0;
        t!("Unsaved work may be lost. Only you can allow this, with your own keyboard or mouse; clicks and keys from agents do not count.")
            .clone_into(&mut question.sheet.text);
        Some(question)
    }
}
