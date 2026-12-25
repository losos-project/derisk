//! Showing the tour at the first login that has not seen it.

use std::path::PathBuf;

use derisk_actions::action::Action;
use derisk_shell_ui::tutorial;
use tracing::warn;

use super::Session;

/// Where finishing the tour is remembered, and whether this login has looked
/// for that yet.
pub(super) struct Tour {
    mark: Option<PathBuf>,
    checked: bool,
}

impl Default for Tour {
    fn default() -> Self {
        Self {
            mark: tutorial::mark_path(),
            checked: false,
        }
    }
}

impl Tour {
    /// Remembers that the person saw it.
    pub(super) fn remember(&self) {
        let Some(mark) = &self.mark else {
            return;
        };
        let written = mark
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(mark, ""));
        if let Err(e) = written {
            warn!(path = %mark.display(), error = %e, "cannot remember the tour was seen");
        }
    }
}

impl Session {
    /// Starts the tour once the startup animation ends, in a login that has
    /// not seen it.
    pub(super) fn offer_tour(&mut self) {
        if self.tour.checked || !self.startup_done() || self.lock.is_locked() {
            return;
        }
        self.tour.checked = true;
        if self.tour.mark.as_ref().is_some_and(|m| !m.exists()) {
            self.dispatch(vec![Action::Tutorial {
                visible: Some(true),
            }]);
            self.redraw = true;
        }
    }
}
