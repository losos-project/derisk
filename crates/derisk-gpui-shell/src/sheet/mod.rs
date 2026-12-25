//! The session's own dialogs, drawn by GPUI inside its compositor: polkit's
//! request to authenticate, a choice an app asked for, a window that stopped
//! responding, the report of a problem, and the question before the computer
//! powers off.
//!
//! The session paints this [`Overlay`](crate::overlay::Overlay) over the
//! dimmed desktop and only passes on real input, so an agent cannot answer.

mod keys;
mod parts;
mod render;
mod view;

use std::{fmt, sync::Arc};

use derisk_report::Report;
pub use mcsapi_ui::dialog::{ActionRole, DialogAction};
pub use view::SheetView;

/// How a sheet is laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    /// A dialog: the buttons at the right, and Enter answers the default.
    #[default]
    Dialog,
    /// A question before something is lost: smaller, the buttons under the
    /// text, and Enter answers the button that has the focus.
    Card,
}

impl Style {
    /// Room between the edge of the window and what is in it.
    #[must_use]
    pub fn padding(self) -> f32 {
        match self {
            Self::Dialog => 24.0,
            Self::Card => 12.0,
        }
    }
}

/// The field of a sheet that asks for something to be typed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Field {
    /// Shown while it is empty.
    pub hint: String,
    /// Whether what is typed is hidden.
    pub secret: bool,
    /// Whether it takes typing now.
    pub editable: bool,
    /// The line under it.
    pub status: String,
    /// Whether that line reports a failure.
    pub error: bool,
}

/// One option of a sheet that asks to pick one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    /// What it is.
    pub label: String,
    /// A second, quieter line.
    pub detail: Option<String>,
}

/// A problem report on a sheet. Two are the same while it is the same one,
/// unchanged.
#[derive(Clone)]
pub struct Paper(pub Arc<Report>);

impl PartialEq for Paper {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Debug for Paper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Paper").finish_non_exhaustive()
    }
}

/// What a dialog shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    /// Names the question: another number is another question, which starts
    /// with an empty field and the first row picked.
    pub id: u64,
    /// How it is laid out.
    pub style: Style,
    /// How wide it is, without the padding.
    pub width: f32,
    /// How high it may be, without the padding: what is over the buttons
    /// scrolls then.
    pub height: f32,
    /// The heading.
    pub title: String,
    /// The text under it.
    pub text: String,
    /// Who may answer, when there is more than one to choose from, or the
    /// one who does.
    pub people: Vec<String>,
    /// Index into `people`.
    pub person: usize,
    /// The field, when something is to be typed.
    pub field: Option<Field>,
    /// The report, when it shows one.
    pub paper: Option<Paper>,
    /// The options, when one is to be picked.
    pub rows: Vec<Row>,
    /// The buttons, in reading order.
    pub actions: Vec<DialogAction>,
}

impl Sheet {
    /// Whether it has a report whose note can still be written.
    pub(crate) fn noted(&self) -> bool {
        self.paper.as_ref().is_some_and(|paper| paper.0.can_send())
    }

    /// The button Enter presses before Tab moved the focus.
    #[must_use]
    pub fn first_focus(&self) -> Option<usize> {
        match self.style {
            Style::Dialog => DialogAction::default_index(&self.actions),
            Style::Card => DialogAction::cancel_index(&self.actions),
        }
    }
}

/// What the person did.
#[derive(Clone, PartialEq, Eq)]
pub enum Reply {
    /// Pressed a button.
    Press {
        /// Which of the sheet's `actions`.
        action: usize,
        /// The row picked by then.
        row: usize,
        /// What is in the field, or in the report's note.
        typed: String,
    },
    /// Chose who answers.
    Person(usize),
    /// Started or stopped having something in the field.
    Typing(bool),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(style: Style) -> Sheet {
        Sheet {
            style,
            actions: vec![
                DialogAction::new("Cancel", ActionRole::Cancel),
                DialogAction::new("Power off", ActionRole::Default),
            ],
            ..Sheet::default()
        }
    }

    #[test]
    fn enter_keeps_what_a_card_would_lose() {
        assert_eq!(sheet(Style::Dialog).first_focus(), Some(1));
        assert_eq!(sheet(Style::Card).first_focus(), Some(0));
    }
}
