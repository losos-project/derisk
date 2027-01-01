//! Opening and folding the groups of rows.

use super::{Prompt, pick::Pick};
use crate::{
    palette::{Entry, Place},
    shell::Shell,
};

impl Prompt {
    /// Opens the group with this key under its row, or folds it, and picks
    /// its row.
    pub(super) fn turn(&mut self, key: &str, shell: &Shell) {
        let before = self.unfolded.len();
        self.unfolded.retain(|open| open != key);
        if self.unfolded.len() == before {
            self.unfolded.push(key.to_owned());
        }
        let rows = self.rows(shell);
        let at = rows.iter().position(|row| row.key() == key);
        if let Some(at) = at {
            self.picked = Pick::At(at);
        }
        self.armed = None;
        self.message = None;
    }

    /// Opens the picked row's group, if it is folded.
    pub(super) fn unfold(&mut self, shell: &Shell) {
        let picked = self.rows(shell).into_iter().nth(self.selected());
        if let Some(row) = picked.filter(|row| row.place() == Place::Folded) {
            self.turn(&row.key(), shell);
        }
    }

    /// Folds the group the picked row opened or is in.
    pub(super) fn fold(&mut self, shell: &Shell) {
        let rows = self.rows(shell);
        let picked = rows.get(self.selected()).map(Entry::place);
        if !matches!(picked, Some(Place::Open | Place::Within)) {
            return;
        }
        let mut above = rows[..=self.selected()].iter().rev();
        if let Some(row) = above.find(|row| row.place() == Place::Open) {
            self.turn(&row.key(), shell);
        }
    }
}
