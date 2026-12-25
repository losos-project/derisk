//! What the session's dialogs ask.

use derisk_actions::{report::Reported, systemd::SessionOp};
use derisk_gpui_shell::sheet::{ActionRole, DialogAction, Field, Paper, Row, Sheet, Style};
use derisk_nearest::Nearest;

use super::{Act, Asker, Question};
use crate::Session;

impl Question {
    fn new(asker: Asker, title: impl Into<String>, buttons: &[(&str, ActionRole, Act)]) -> Self {
        Self {
            asker,
            sheet: Sheet {
                title: title.into(),
                actions: buttons
                    .iter()
                    .map(|(label, role, _)| DialogAction::new(*label, *role))
                    .collect(),
                ..Sheet::default()
            },
            acts: buttons.iter().map(|(_, _, act)| *act).collect(),
        }
    }

    /// The Cancel every dialog but a hung window's has, and what accepts it.
    fn accept(asker: Asker, title: impl Into<String>, label: &str) -> Self {
        let buttons = [
            ("Cancel", ActionRole::Cancel, Act::Cancel),
            (label, ActionRole::Default, Act::Accept),
        ];
        Self::new(asker, title, &buttons)
    }
}

impl Session {
    /// The dialog to show now: polkit's first, since a person waits for it,
    /// then a choice, a report, a window that stopped responding and the
    /// session's own.
    pub(super) fn question(&self) -> Option<Question> {
        let mut question = self
            .polkit_question()
            .or_else(|| self.choice_question())
            .or_else(|| self.report_question())
            .or_else(|| self.hung_question())
            .or_else(|| self.session_question())?;
        let sheet = &mut question.sheet;
        let (width, height): (f32, f32) = (self.output.0.nearest(), self.output.1.nearest());
        sheet.width = sheet.width.min(width - 80.0);
        sheet.height = height - 2.0 * (sheet.style.padding() + 8.0);
        Some(question)
    }

    /// What the app wants to do, who is asked, and the field for whatever
    /// PAM asks. The line under it has the fingerprint reader's prompt.
    fn polkit_question(&self) -> Option<Question> {
        let prompt = self.polkit.first()?;
        let dialog = &prompt.dialog;
        let asker = Asker::Polkit(prompt.cookie.clone());
        let mut question = Question::accept(asker, "Authentication required", "Authenticate");
        let (status, error) = dialog.status();
        question.sheet = Sheet {
            width: 400.0,
            text: dialog.message.clone(),
            people: dialog.identities.iter().map(|w| w.name.clone()).collect(),
            person: dialog.chosen,
            field: Some(Field {
                hint: dialog.hint().to_owned(),
                secret: dialog.secret(),
                editable: dialog.editable(),
                status: status.to_owned(),
                error,
            }),
            ..question.sheet
        };
        Some(question)
    }

    /// A choice an app asked the person to make, such as the screen to share.
    fn choice_question(&self) -> Option<Question> {
        let choice = self.choices.first()?;
        let mut question = Question::accept(Asker::Choice, &choice.title, "Share");
        question.sheet.width = 420.0;
        question.sheet.rows = choice.options.iter().map(|o| Self::choice_row(o)).collect();
        Some(question)
    }

    /// The report of a problem: what happened, its text as it would be sent,
    /// and then the sign-in and where it went.
    fn report_question(&self) -> Option<Question> {
        let Reported { summary, reporter } = self.report.as_ref()?;
        let report = &reporter.report;
        let cancel = ("Cancel", ActionRole::Cancel, Act::Cancel);
        let buttons = if report.sent() {
            vec![("Done", ActionRole::Default, Act::Cancel)]
        } else if report.can_send() {
            vec![cancel, ("Send", ActionRole::Default, Act::Accept)]
        } else {
            vec![cancel]
        };
        let mut question = Question::new(Asker::Report, summary, &buttons);
        question.sheet.width = 560.0;
        question.sheet.paper = Some(Paper(report.clone()));
        Some(question)
    }

    /// The card of the first window that stopped responding and nobody chose
    /// to wait for. Enter waits, since ending it loses what it has not saved.
    fn hung_question(&self) -> Option<Question> {
        let window = self.hung.iter().find(|h| !h.waiting)?.window;
        let (app, _) = self.shell.window_label(window)?;
        let name = self.shell.apps.look(app).name;
        let can_quit = self.pids.contains_key(&window);
        let mut buttons = Vec::new();
        if self.shell.can_report {
            buttons.push(("Report", ActionRole::Other, Act::Report));
        }
        if can_quit {
            buttons.push(("Force Quit", ActionRole::Other, Act::ForceQuit));
        }
        buttons.push(("Wait", ActionRole::Default, Act::Cancel));
        let title = format!("{name} isn\u{2019}t responding");
        let mut question = Question::new(Asker::Hung(window), title, &buttons);
        question.sheet.width = 420.0;
        let text = if can_quit {
            "It has stopped answering. It may still be busy with something and come back; forcing it to quit loses anything it has not saved."
        } else {
            "It has stopped answering. It may still be busy with something and come back."
        };
        text.clone_into(&mut question.sheet.text);
        Some(question)
    }

    /// Whether to go on with an operation that loses unsaved work.
    fn session_question(&self) -> Option<Question> {
        let (verb, button) = match self.shell.pending_confirmation()? {
            SessionOp::Logout => ("log out", "Log out"),
            SessionOp::Reboot => ("restart the computer", "Restart"),
            SessionOp::PowerOff => ("power off the computer", "Power off"),
            SessionOp::Lock | SessionOp::SwitchUser | SessionOp::Suspend | SessionOp::Hibernate => {
                ("change the session", "Continue")
            }
        };
        let title = if self.shell.confirmation_from_agent() {
            format!("An agent asked to {verb}")
        } else {
            format!("Do you want to {verb}?")
        };
        let mut question = Question::accept(Asker::Session, title, button);
        question.sheet.style = Style::Card;
        question.sheet.width = 574.0;
        "Unsaved work may be lost. Only you can allow this, with your own keyboard or mouse; clicks and keys from agents do not count."
            .clone_into(&mut question.sheet.text);
        Some(question)
    }

    /// How an option of a choice reads on screen. The screen-cast portal
    /// names screens `Monitor: <name> <description>` and windows
    /// `Window: <title> (<identifier>)`.
    fn choice_row(option: &str) -> Row {
        let row = |label: &str, detail: Option<&str>| Row {
            label: label.to_owned(),
            detail: detail.map(str::to_owned),
        };
        if let Some(screen) = option.strip_prefix("Monitor: ") {
            return row("Entire screen", Some(screen));
        }
        if let Some(window) = option.strip_prefix("Window: ") {
            let title = window.rsplit_once(" (").map_or(window, |(title, _)| title);
            return row(title, Some("Window"));
        }
        row(option, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_read_as_a_screen_or_a_windows_title() {
        let row = |option| {
            let row = Session::choice_row(option);
            (row.label, row.detail)
        };
        assert_eq!(
            row("Monitor: Virtual-1 Unknown Unknown"),
            (
                "Entire screen".to_owned(),
                Some("Virtual-1 Unknown Unknown".to_owned())
            )
        );
        assert_eq!(
            row("Window: Notes (a (b) c) (12)"),
            ("Notes (a (b) c)".to_owned(), Some("Window".to_owned()))
        );
        assert_eq!(row("Something else"), ("Something else".to_owned(), None));
    }
}
