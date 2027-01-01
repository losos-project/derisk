//! Opening a group of rows and going back.

use super::{Prompt, pick::Pick};
use crate::{palette::Group, shell::Shell};

/// The group that is open.
pub(super) struct Inside {
    pub(super) group: Group,
    /// What was typed when it was opened.
    typed: String,
}

impl Prompt {
    /// The group whose rows are listed, if one is open.
    #[must_use]
    pub fn inside(&self) -> Option<&Group> {
        self.inside.as_ref().map(|inside| &inside.group)
    }

    /// Lists the rows of `group` alone. The typed text goes on narrowing
    /// them, unless it found the group itself and so matches them all.
    pub(super) fn enter(&mut self, group: Group, shell: &Shell) {
        let typed = self.query.clone();
        self.inside = Some(Inside { group, typed });
        self.armed = None;
        self.message = None;
        let matching = self.rows(shell).len();
        let typed = std::mem::take(&mut self.query);
        if matching < self.rows(shell).len() {
            self.query = typed;
        } else if !typed.is_empty() {
            self.revision += 1;
        }
        self.picked = Pick::At(0);
    }

    /// Back to every row, with the open group picked and the text that
    /// found it.
    pub(super) fn leave(&mut self, shell: &Shell) {
        let Some(Inside { group, typed }) = self.inside.take() else {
            return;
        };
        if self.query != typed {
            self.query = typed;
            self.revision += 1;
        }
        let key = group.key();
        let rows = self.rows(shell);
        let at = rows.iter().position(|row| row.key() == key);
        self.picked = at.map_or(Pick::Best, Pick::At);
        self.armed = None;
        self.message = None;
    }
}
