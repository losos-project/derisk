//! The session's dialogs, drawn by GPUI inside the compositor: what is asked
//! ([`Session::question`]), the picture over the dimmed desktop, and the keys
//! and the pointer on their way to it.
//!
//! Only real input reaches a dialog, so an agent driving the desktop cannot
//! authenticate, share the screen, end a process or power off for the
//! person. Its Escape cancels.

mod answer;
mod app;
mod keys;
mod leave;
mod paint;
mod question;

use derisk_gpui_shell::sheet::{ActionRole, Sheet, SheetView};
use mcsapi::WindowId;
use mcsapi_compositor::GpuiPicture;

use super::{Session, overlay::Link};

/// Whose question is on screen.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Asker {
    /// polkit's request with this cookie.
    Polkit(String),
    /// A program on this connection, for an app.
    App(u64),
    /// The first choice an app is waiting for.
    Choice,
    /// The report of a problem.
    Report,
    /// A window that stopped responding.
    Hung(WindowId),
    /// The session, before it loses unsaved work.
    Session,
}

/// What a dialog's button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Cancel,
    Accept,
    ForceQuit,
    Report,
}

/// A dialog to show: who asks, what it looks like, and its buttons' meaning,
/// in the order of [`Sheet::actions`].
struct Question {
    asker: Asker,
    sheet: Sheet,
    acts: Vec<Act>,
}

/// The session's part of its dialogs.
#[derive(Default)]
pub(super) struct Layer {
    pub(super) link: Link<SheetView>,
    /// The question on screen.
    shown: Option<Question>,
    /// What programs ask, the first of them on screen.
    asking: Vec<app::Asking>,
    /// The number the last question had.
    last: u64,
    /// Whether something is in the field.
    typing: bool,
}

impl Layer {
    /// Whether something is typed into a dialog's field.
    pub(super) fn typing(&self) -> bool {
        self.typing
    }

    /// The question's picture, once the app drew it at its size.
    fn ready(&self) -> Option<&GpuiPicture> {
        let id = self.shown.as_ref()?.sheet.id;
        let picture = self.link.picture();
        picture.filter(|picture| picture.title == SheetView::title(id))
    }
}

impl Session {
    /// Whether a dialog drawn by GPUI is on screen, or about to be.
    pub(super) fn sheet_up(&self) -> bool {
        self.sheet.shown.is_some()
    }
}
