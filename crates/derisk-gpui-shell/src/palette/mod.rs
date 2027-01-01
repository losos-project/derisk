//! The command palette, drawn by GPUI inside the session's compositor.
//!
//! The session knows the rows, what is picked and the conversation; the
//! window has the field and says what was typed and pressed. The card around
//! it, and how that grows out of the search button, is the session's too.

mod chat;
mod field;
mod keys;
mod render;
mod row;
mod rows;
mod steps;
mod view;

use derisk_words::t;
pub use view::PaletteView;

use crate::{
    icon::Icon,
    overlay::{Hand, Pace},
};

/// What is shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    /// Another number makes the field take over `query`.
    pub revision: u64,
    /// What the field starts with.
    pub query: String,
    /// How wide the card is.
    pub width: f32,
    /// How high it may be.
    pub height: f32,
    /// How fast things in it move.
    pub pace: Pace,
    /// What is under the field.
    pub body: Body,
    /// What a second Enter does, or what went wrong.
    pub message: Option<String>,
    /// The name of the group whose rows are listed alone, if one is open.
    pub inside: Option<String>,
}

/// What is under the field.
#[derive(Clone, Debug, PartialEq)]
pub enum Body {
    /// What was found, and which row Enter runs.
    Search(Vec<Row>, usize),
    /// The conversation with the assistant.
    Chat(Chat),
}

/// One thing found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Tells it from the others.
    pub key: String,
    /// What it is listed under.
    pub heading: &'static str,
    /// Its picture.
    pub icon: Icon,
    /// Its name.
    pub title: String,
    /// More about it.
    pub detail: String,
    /// The keys that do the same.
    pub shortcut: Option<String>,
    /// What it stands for.
    pub kind: Kind,
}

/// What a row stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// One thing to run.
    One,
    /// More rows, which it opens.
    Group,
    /// A notification, which can be dismissed.
    Notification,
}

/// The conversation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Chat {
    /// The language model that answers, if one does.
    pub model: Option<String>,
    /// Whether it is at it.
    pub running: bool,
    /// Oldest first.
    pub turns: Vec<Turn>,
}

/// A request and what came of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    /// Its number.
    pub id: u64,
    /// Who asked.
    pub who: &'static str,
    /// What was asked.
    pub request: String,
    /// What it takes, in order.
    pub steps: Vec<Step>,
    /// How it went.
    pub reply: String,
    /// Whether it went wrong.
    pub failed: bool,
    /// Whether nothing is left to do.
    pub settled: bool,
    /// Whether it came in while the palette is open, and so moves.
    pub fresh: bool,
}

/// One step of a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// What it does.
    pub label: String,
    /// How it went.
    pub mark: Mark,
}

/// How a step went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Applied.
    Done,
    /// Waits for an app's window.
    Waiting,
    /// Waits for the person to allow it.
    Asking,
    /// Went wrong.
    Failed,
    /// Not tried, since one before it failed.
    Skipped,
}

impl Mark {
    /// What its icon says.
    fn name(self) -> &'static str {
        match self {
            Self::Done => t!("Done"),
            Self::Waiting => t!("Waiting for its window"),
            Self::Asking => t!("Waiting for your answer"),
            Self::Failed => t!("Failed"),
            Self::Skipped => t!("Not tried"),
        }
    }
}

/// Something pressed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Press {
    /// The next row.
    Down,
    /// The row before.
    Up,
    /// The picked row, or the request.
    Enter,
    /// Backspace with nothing typed, or the way out of a group.
    Back,
    /// The arrow that opens the picked row's group.
    Open,
    /// The row with this key.
    Row(String),
    /// The × of the row with this key, or Delete on it.
    Dismiss(String),
    /// "Dismiss all" over the notifications.
    DismissAll,
    /// "New" over the conversation.
    Clear,
    /// "Stop" over the model's request.
    Stop,
    /// Whether the model may do the step it asks about.
    Allow(bool),
}

/// What was done to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Did {
    /// The field has this text now.
    Typed(String),
    /// Something was pressed.
    Pressed(Press),
}

/// What was done, whose hand did it, and in answer to which revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    /// The person's, or an agent's.
    pub hand: Hand,
    /// [`Palette::revision`] when it was done.
    pub revision: u64,
    /// What.
    pub did: Did,
}
