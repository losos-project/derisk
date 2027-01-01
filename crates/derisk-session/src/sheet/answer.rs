//! What the person's answers do.

use derisk_actions::{action::Action, report::Problem};
use derisk_dialogs::Answer;
use derisk_gpui_shell::sheet::Reply;
use serde_json::json;

use super::{Act, Asker};
use crate::{Session, force_quit};

impl Session {
    /// Takes what the person did to the dialog numbered `id`. One that is no
    /// longer on screen has nothing to answer.
    pub(crate) fn sheet_reply(&mut self, (id, reply): (u64, Reply)) {
        let Some(shown) = self.sheet.shown.as_ref().filter(|q| q.sheet.id == id) else {
            return;
        };
        self.redraw = true;
        match reply {
            Reply::Typing(typing) => self.sheet.typing = typing,
            Reply::Person(person) => self.polkit_person(person),
            Reply::Answer(answer) => self.app_answered(&answer),
            Reply::Press { action, row, typed } => {
                if let Some(&act) = shown.acts.get(action) {
                    self.sheet_act(act, row, typed);
                }
            }
        }
    }

    /// Does what a button of the dialog on screen stands for.
    pub(super) fn sheet_act(&mut self, act: Act, row: usize, typed: String) {
        let Some(shown) = &self.sheet.shown else {
            return;
        };
        match shown.asker.clone() {
            // It stays until polkit's helper has checked the answer.
            Asker::Polkit(_) => return self.polkit_act(act, typed),
            // So does a report, until it was sent.
            Asker::Report => return self.report_act(act, &typed),
            // What is filled in comes with the answer; this is only a no.
            Asker::App(_) => return self.app_answered(&Answer::no()),
            Asker::Choice => self.choice_act(act, row),
            Asker::Hung(window) => self.hung_act(act, window),
            Asker::Session => {
                // Only real input gets here, however an agent moved the
                // pointer since.
                let synthetic = self.shell.synthetic_input();
                self.shell.set_synthetic_input(false);
                self.dispatch(vec![Action::Confirm {
                    accept: act == Act::Accept,
                }]);
                self.shell.set_synthetic_input(synthetic);
            }
        }
        // The next question is another one, even if it asks the same.
        self.sheet.shown = None;
    }

    fn polkit_act(&mut self, act: Act, typed: String) {
        let Some(prompt) = self.polkit.first_mut() else {
            return;
        };
        let reply = if act == Act::Accept {
            prompt.dialog.answer = typed;
            prompt.dialog.submit().map(derisk_polkit::Reply::Answer)
        } else {
            Some(derisk_polkit::Reply::Cancel)
        };
        self.polkit_reply(reply);
    }

    fn polkit_person(&mut self, person: usize) {
        let chosen = self
            .polkit
            .first_mut()
            .is_some_and(|prompt| prompt.dialog.choose(person));
        self.polkit_reply(chosen.then_some(derisk_polkit::Reply::Identity(person)));
    }

    fn polkit_reply(&mut self, reply: Option<derisk_polkit::Reply>) {
        if let (Some(prompt), Some(reply)) = (self.polkit.first(), reply)
            && prompt.replies.send(reply).is_err()
        {
            // Its request already ended; the dialog goes with it.
            self.polkit.remove(0);
        }
    }

    fn choice_act(&mut self, act: Act, row: usize) {
        if self.choices.is_empty() {
            return;
        }
        let choice = self.choices.remove(0);
        let answer = match choice.options.get(row) {
            Some(option) if act == Act::Accept => json!({"ok": true, "result": option}),
            _ => json!({"ok": false, "error": "cancelled"}),
        };
        let _ = choice.reply.send(answer.to_string());
    }

    fn report_act(&mut self, act: Act, note: &str) {
        let Some(report) = &mut self.report else {
            return;
        };
        if act == Act::Accept {
            report.reporter.send(note);
        } else {
            report.reporter.cancel();
            self.report = None;
        }
    }

    fn hung_act(&mut self, act: Act, window: mcsapi::WindowId) {
        let Some(hung) = self.hung.iter_mut().find(|h| h.window == window) else {
            return;
        };
        hung.waiting = true;
        match act {
            Act::ForceQuit => {
                if let Some(&pid) = self.pids.get(&window) {
                    force_quit(pid);
                }
            }
            Act::Report => {
                let Some((app, _)) = self.shell.window_label(window) else {
                    return;
                };
                let problem = Problem::NotResponding {
                    app: app.to_owned(),
                    pid: None,
                    seconds: 0,
                };
                self.open_report(problem, Some(window));
            }
            Act::Accept | Act::Cancel => {}
        }
    }
}
