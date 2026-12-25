//! Why the shell refused, and what a run of actions did.

use derisk_actions::{action::Effect, systemd::SessionOp};

/// A shell operation failure.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error, miette::Diagnostic)]
pub enum Error {
    /// An mcsapi policy error.
    #[error(transparent)]
    #[diagnostic(code(crate::shell::policy))]
    Policy(#[from] mcsapi::Error),
    /// The window is not managed.
    #[error("unknown window: {0}")]
    #[diagnostic(code(crate::shell::unknown_window))]
    UnknownWindow(u64),
    /// The workspace does not exist.
    #[error("unknown workspace: {0}")]
    #[diagnostic(code(crate::shell::unknown_workspace))]
    UnknownWorkspace(u64),
    /// The action needs a focused window and there is none.
    #[error("no focused window")]
    #[diagnostic(code(crate::shell::no_focused_window))]
    NoFocusedWindow,
    /// A destructive session operation was not confirmed by the user.
    #[error("{0:?} needs explicit confirmation (set \"confirmed\": true)")]
    #[diagnostic(code(crate::shell::needs_confirmation))]
    NeedsConfirmation(SessionOp),
    /// An agent or injected input asked for a destructive session
    /// operation; it waits for the person to confirm it on screen.
    #[error("{0:?} is waiting for the person at the computer to confirm it on screen")]
    #[diagnostic(code(crate::shell::confirm_on_screen))]
    ConfirmOnScreen(SessionOp),
    /// The app name is not a plain command or desktop-file ID.
    #[error("not a launchable app name: {0:?}")]
    #[diagnostic(code(crate::shell::not_launchable))]
    NotLaunchable(String),
    /// No tray item has this ID.
    #[error("unknown tray item: {0:?}")]
    #[diagnostic(code(crate::shell::unknown_tray_item))]
    UnknownTrayItem(String),
    /// No custom widget has that button.
    #[error("widget {0:?} has no button {1:?}")]
    #[diagnostic(code(crate::shell::unknown_widget_button))]
    UnknownWidgetButton(String, String),
    /// Unit actions only apply to currently failed user units.
    #[error("not a failed user unit: {0:?}")]
    #[diagnostic(code(crate::shell::unknown_unit))]
    UnknownUnit(String),
    /// The path is not an absolute path to an existing, non-executable file
    /// or folder.
    #[error("cannot open {0:?}")]
    #[diagnostic(code(crate::shell::not_openable))]
    NotOpenable(String),
    /// The window is from an untrusted machine, whose windows may not be
    /// kept on top of others: one could sit over another window and pass
    /// itself off as part of it.
    #[error("windows from {0}, an untrusted machine, cannot be kept on top")]
    #[diagnostic(code(crate::shell::untrusted_on_top))]
    UntrustedOnTop(String),
    /// The assistant did not understand this request.
    #[error("I don't know how to \"{0}\"")]
    #[diagnostic(code(crate::shell::not_understood))]
    NotUnderstood(String),
    /// Not a valid desktop action ID.
    #[error("not a desktop action ID: {0:?}")]
    #[diagnostic(code(crate::shell::unknown_action))]
    UnknownAction(String),
    /// No web search engine has been chosen in Settings.
    #[error("no search engine chosen in Settings")]
    #[diagnostic(code(crate::shell::no_search_engine))]
    NoSearchEngine,
    /// No program registered this palette source, or it has gone.
    #[error("no program registered palette source {0:?}")]
    #[diagnostic(code(crate::shell::unknown_palette_source))]
    UnknownPaletteSource(String),
}

/// What running a sequence of actions did.
///
/// A failing action stops the rest, but the actions before it stay applied,
/// so their effects (launching an app, say) must still be carried out:
/// `effects` holds them whether or not `result` is an error.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct Outcome {
    /// Effects of the actions that were applied.
    pub effects: Vec<Effect>,
    /// The error that stopped the run, if any.
    pub result: Result<(), Error>,
}

impl Outcome {
    /// The effects, if every action applied.
    ///
    /// # Errors
    /// The error that stopped the run; the effects of the actions before it
    /// are dropped.
    pub fn into_result(self) -> Result<Vec<Effect>, Error> {
        self.result.map(|()| self.effects)
    }
}
