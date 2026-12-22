//! The session's dialogs, drawn by GPUI inside the compositor: what is asked
//! ([`Session::question`]), the picture over the dimmed desktop, and the keys
//! and the pointer on their way to it.
//!
//! Only real input reaches a dialog, so an agent driving the desktop cannot
//! authenticate, share the screen, end a process or power off for the
//! person. Its Escape cancels.

mod answer;
mod keys;
mod paint;
mod question;

use std::sync::{Arc, OnceLock};

use derisk_gpui::sheet::{Caller, Sheet, Sheets};
use mcsapi::WindowId;
use mcsapi_compositor::{GpuiPicture, Remote, smithay_gpui::Handle};

use super::{Session, chrome_bar::input::Router};

/// Whose question is on screen.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Asker {
    /// polkit's request with this cookie.
    Polkit(String),
    /// The first choice an app is waiting for.
    Choice,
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
    caller: Option<Caller>,
    remote: Arc<OnceLock<Remote<Session>>>,
    /// The question on screen.
    shown: Option<Question>,
    /// The number the last question had.
    last: u64,
    /// Whether something is in the field.
    typing: bool,
    handle: Option<Handle>,
    /// What the app drew last, whichever question that was for.
    picture: Option<GpuiPicture>,
    router: Router,
    /// The scale the window was last told to draw at, as bits.
    scaled: Option<u32>,
}

impl Layer {
    /// The app's end, to start in the compositor's GPUI app.
    pub(super) fn sheets(&mut self) -> Sheets {
        let remote = self.remote.clone();
        let (caller, sheets) = Sheets::new(move |id, reply| {
            if let Some(remote) = remote.get() {
                remote.run(move |session: &mut Session| session.sheet_reply(id, reply));
            }
        });
        self.caller = Some(caller);
        sheets
    }

    /// Lets the answers reach the session.
    pub(super) fn attach(remote: &Remote<Session>) {
        let answers = remote.clone();
        remote.run(move |session: &mut Session| {
            let _ = session.sheet.remote.set(answers);
        });
    }

    /// Whether something is typed into a dialog's field.
    pub(super) fn typing(&self) -> bool {
        self.typing
    }

    /// The question's picture, once the app drew it at its size.
    fn ready(&self) -> Option<&GpuiPicture> {
        let id = self.shown.as_ref()?.sheet.id;
        self.picture
            .as_ref()
            .filter(|picture| picture.title == Sheets::title(id))
    }
}

impl Session {
    /// Whether a dialog drawn by GPUI is on screen, or about to be.
    pub(super) fn sheet_up(&self) -> bool {
        self.sheet.shown.is_some()
    }
}
