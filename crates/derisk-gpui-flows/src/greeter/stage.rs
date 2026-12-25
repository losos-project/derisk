//! What the login screen is asking for, and the field that asks it.

use derisk_login::greetd::{Login, Phase};
use gpui::{AppContext as _, Context, Entity};
use mcsapi_components_gpui::TextInput;

use super::Greeter;

/// What the field takes now.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    /// Who is logging in.
    User,
    /// PAM's question, hidden as it is typed when `secret`.
    Prompt {
        /// Whether to hide what is typed.
        secret: bool,
    },
    /// Nothing: a request is with greetd.
    Busy,
}

/// The stage and the hint a field was made for. A field's hint cannot change,
/// so a new hint is a new field.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Shown {
    stage: Stage,
    hint: String,
}

impl Shown {
    /// What `login` is asking for now.
    pub fn of(login: &Login) -> Self {
        let stage = match login.phase() {
            Phase::User => Stage::User,
            Phase::Prompt { secret, .. } => Stage::Prompt { secret: *secret },
            _ => Stage::Busy,
        };
        Self {
            stage,
            hint: login.hint().to_owned(),
        }
    }

    /// The stage.
    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// A field for this stage, holding what `login` has of it.
    pub fn field<T: 'static>(&self, login: &Login, cx: &mut Context<T>) -> Entity<TextInput> {
        let (text, masked, busy) = match self.stage {
            Stage::User => (login.username.clone(), false, false),
            Stage::Prompt { secret } => (login.answer.clone(), secret, false),
            Stage::Busy => (String::new(), true, true),
        };
        let hint = self.hint.clone();
        cx.new(move |cx| {
            let mut input = TextInput::new(cx)
                .text_size(18.0)
                .placeholder(hint)
                .masked(masked)
                .with_text(text);
            input.set_disabled(busy);
            input
        })
    }
}

impl Greeter {
    /// Replaces the field when the question changed.
    pub(super) fn follow_question(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) {
        let now = Shown::of(&self.login);
        if now == self.shown {
            return;
        }
        self.shown = now;
        self.field = self.shown.field(&self.login, cx);
        self.watch_field(cx);
        self.focus(window, cx);
        cx.notify();
    }

    /// Takes what is typed into the conversation's state.
    pub(super) fn watch_field(&mut self, cx: &mut Context<Self>) {
        let stage = self.shown.stage();
        self.field_edits = Some(cx.observe(&self.field, move |this: &mut Self, field, cx| {
            let text = field.read(cx).text().to_owned();
            match stage {
                Stage::User => this.login.username = text,
                Stage::Prompt { .. } => this.login.answer = text,
                Stage::Busy => {}
            }
            cx.notify();
        }));
    }

    /// The field is the only thing that takes keys, so it keeps the focus.
    pub(super) fn focus(&self, window: &mut gpui::Window, cx: &mut Context<Self>) {
        self.field.update(cx, |field, cx| field.focus(window, cx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_login_asks_who() {
        let login = Login::new(String::new(), vec!["true".into()], Vec::new());
        let shown = Shown::of(&login);
        assert_eq!(shown.stage(), Stage::User);
        assert_eq!(shown, Shown::of(&login));
    }
}
