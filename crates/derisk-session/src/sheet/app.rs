//! What a program on the agent socket asks the person, as derisk's portal
//! does for an app. The answer comes as an event, so a program that gives up
//! only has to hang up.

use std::sync::mpsc;

use derisk_dialogs::{Answer, Question as Asked};
use derisk_gpui_shell::sheet::{DialogAction, Sheet};
use mcsapi_compositor::{self as compositor, TextField};
use serde_json::{Value, json};

use super::{Act, ActionRole, Asker, Question};
use crate::{Session, agent_line};

/// A question, from the connection that waits for the answer.
pub(super) struct Asking {
    conn: u64,
    question: Asked,
    events: mpsc::Sender<String>,
}

impl Session {
    /// Asks the person `question` for the connection `conn`, after everyone
    /// who asked before.
    pub(crate) fn ask_person(
        &mut self,
        conn: u64,
        question: Asked,
        events: &mpsc::Sender<String>,
    ) -> agent_line::Answer {
        if self.sheet.asking.iter().any(|asking| asking.conn == conn) {
            return Err("it asks something already".to_owned());
        }
        self.shell.pointer_up();
        self.sheet.asking.push(Asking {
            conn,
            question,
            events: events.clone(),
        });
        self.question_field();
        Ok(Value::Null)
    }

    /// Takes back what the connection `conn` asked.
    pub(crate) fn asker_gone(&mut self, conn: u64) {
        let before = self.sheet.asking.len();
        self.sheet.asking.retain(|asking| asking.conn != conn);
        if self.sheet.asking.len() != before {
            self.question_field();
            self.redraw = true;
        }
    }

    /// Whether a program's question waits for the person.
    pub(crate) fn is_asked(&self) -> bool {
        !self.sheet.asking.is_empty()
    }

    /// Whether the question on screen takes a password.
    pub(crate) fn is_asked_secret(&self) -> bool {
        let asking = self.sheet.asking.first();
        asking.is_some_and(|asking| asking.question.is_secret())
    }

    /// The first question that waits.
    pub(super) fn app_question(&self) -> Option<Question> {
        let asking = self.sheet.asking.first()?;
        let sheet = Sheet::asking(asking.question.clone());
        let act = |action: &DialogAction| match action.role {
            ActionRole::Cancel => Act::Cancel,
            _ => Act::Accept,
        };
        Some(Question {
            asker: Asker::App(asking.conn),
            acts: sheet.actions.iter().map(act).collect(),
            sheet,
        })
    }

    /// Hands the person's `answer` to the one who asked what is on screen.
    pub(super) fn app_answered(&mut self, answer: &Answer) {
        let shown = self.sheet.shown.take();
        let Some(Asker::App(conn)) = shown.map(|shown| shown.asker) else {
            return;
        };
        let asking = &mut self.sheet.asking;
        if let Some(at) = asking.iter().position(|asking| asking.conn == conn) {
            let event = json!({"event": "answer", "answer": answer});
            // One that hung up meanwhile gets nothing.
            let _ = asking.remove(at).events.send(event.to_string());
        }
        self.question_field();
    }

    /// Tells the on-screen keyboard whether there is a field to type in.
    fn question_field(&mut self) {
        let first = self.sheet.asking.first();
        let field = first
            .filter(|asking| !asking.question.fields().is_empty())
            .map(|asking| TextField {
                password: asking.question.is_secret(),
            });
        compositor::Shell::text_input(self, field);
    }
}

#[cfg(test)]
mod tests;
