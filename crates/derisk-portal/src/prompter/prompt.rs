//! What a program wants asked, in gcr's words and in derisk's.

use derisk_dialogs::{Choice, Field, Question};
use derisk_words::t;

use crate::{chooser::Chooser, options::Options};

/// What is asked for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Kind {
    /// A yes or a no.
    Confirm,
    /// A password.
    Password,
}

impl Kind {
    /// The kind that gcr calls `name`.
    pub(super) fn named(name: &str) -> Option<Self> {
        match name {
            "confirm" => Some(Self::Confirm),
            "password" => Some(Self::Password),
            _ => None,
        }
    }
}

/// The prompt as the program has set it so far: it tells only what changes.
#[derive(Default)]
pub(super) struct Prompt(Options);

impl Prompt {
    pub(super) fn change(&mut self, later: Options) {
        self.0.change(later);
    }

    /// Whether a new password is made, and not an old one asked for.
    pub(super) fn is_new(&self) -> bool {
        self.0.is_on("password-new")
    }

    /// It, as derisk's dialog asks it.
    pub(super) fn question(&self, kind: Kind) -> Question {
        let text = |name| self.0.peek(name);
        let (title, message) = (text("title"), text("message"));
        // GPG writes what belongs before a field.
        let message = message.trim_end_matches(':');
        let button = |name, usual: &str| match Chooser::without_mnemonic(&text(name)) {
            label if label.is_empty() => usual.to_owned(),
            label => label,
        };
        let (heading, name) = match (message, &*title) {
            ("", title) => (title, t!("Security")),
            (message, "") => (message, t!("Security")),
            both => both,
        };
        let question = Question::new(heading).named(name);
        let question = question
            .from_app("", text("caller-window"))
            .because(text("description"), "")
            .warning(text("warning"))
            .icon("dialog-password")
            .buttons(
                button("continue-label", t!("Continue")),
                button("cancel-label", t!("Cancel")),
            );
        let question = match kind {
            Kind::Confirm => question,
            Kind::Password => self.fields().into_iter().fold(question, Question::field),
        };
        let choice = (!text("choice-label").is_empty()).then(|| Choice {
            id: "choice".into(),
            label: Chooser::without_mnemonic(&text("choice-label")),
            options: Vec::new(),
            chosen: self.0.is_on("choice-chosen").to_string(),
        });
        question.choices(choice)
    }

    /// Where the password is typed: twice, if it is a new one.
    fn fields(&self) -> Vec<Field> {
        let mut fields = vec![Field::new("password", t!("Password"), "").secret()];
        if self.is_new() {
            let again = Field::new("again", t!("The same again"), "");
            fields.push(again.secret().repeating("password"));
        }
        fields
    }
}
