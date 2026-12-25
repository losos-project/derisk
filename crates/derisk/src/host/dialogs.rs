//! Dialogs over the desktop: polkit's, and the choices apps ask for.

use std::{sync::mpsc, time::Instant};

use derisk::backlight;
use mcsapi_compositor::{self as compositor, TextField};
use tracing::warn;

use super::session::Session;
use crate::polkit_agent;

/// A choice waiting for the person: the screen to share, say.
pub(super) struct Choice {
    pub(super) title: String,
    pub(super) options: Vec<String>,
    /// Where the answer goes, as an agent protocol response line.
    pub(super) reply: mpsc::Sender<String>,
}

impl Session {
    /// Shows a request from polkit, after any already showing.
    pub(crate) fn polkit_begin(&mut self, prompt: polkit_agent::Prompt) {
        self.shell.pointer_up();
        self.polkit.push(prompt);
        // The keyboard learns no words typed here, and comes up on a
        // touchscreen as it does for any password field.
        compositor::Shell::text_input(self, Some(TextField { password: true }));
    }

    fn polkit_dialog(&mut self, cookie: &str) -> Option<&mut derisk::polkit::AuthDialog> {
        self.polkit
            .iter_mut()
            .find(|p| p.cookie == cookie)
            .map(|p| &mut p.dialog)
    }

    /// What polkit's helper said in the request for `cookie`.
    pub(crate) fn polkit_line(&mut self, cookie: &str, line: &derisk::polkit::HelperLine) {
        if let Some(dialog) = self.polkit_dialog(cookie) {
            dialog.apply(line);
        }
    }

    /// PAM refused an attempt; the request starts another.
    pub(crate) fn polkit_failed(&mut self, cookie: &str) {
        if let Some(dialog) = self.polkit_dialog(cookie) {
            dialog.failed();
        }
    }

    /// The request for `cookie` is over, whichever way it went.
    pub(crate) fn polkit_end(&mut self, cookie: &str) {
        self.polkit.retain(|p| p.cookie != cookie);
        if self.polkit.is_empty() {
            compositor::Shell::text_input(self, None);
        }
    }

    /// Whether a dialog over the desktop takes the pointer and the keys:
    /// polkit's, a choice, a report, or a hung window's card.
    pub(super) fn dialog_open(&self) -> bool {
        !self.polkit.is_empty()
            || !self.choices.is_empty()
            || self.report.is_some()
            || self.hung.iter().any(|h| !h.waiting)
    }

    /// Turns the backlight down while a password is typed into the lock
    /// screen or a polkit dialog, and back up once it is not.
    pub(super) fn dim_for_password(&mut self) {
        let covered_dim = self.watch_privacy();
        let dialogs = self.polkit.iter().map(|p| &p.dialog);
        let field = backlight::Field {
            // The lock screen's process turns it down for its own field.
            shown: !self.polkit.is_empty() || covered_dim,
            typed: covered_dim
                || (self.sheet.typing() && dialogs.clone().any(|d| d.secret() && d.editable())),
            checking: dialogs.clone().any(|d| d.ask().is_some() && !d.editable()),
        };
        if let Some((name, level)) = self.password_dim.update(field, Instant::now())
            && let Err(error) = backlight::set(&name, level)
        {
            warn!(%error, "cannot set the backlight");
        }
    }
}
