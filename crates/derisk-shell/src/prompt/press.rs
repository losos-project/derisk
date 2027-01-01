//! What the palette's keys and rows do.

use super::{Prompt, pick::Pick};
use crate::{
    notification_stack::centre::Order,
    palette::{self, Category, Entry},
    shell::Shell,
};
use derisk_actions::action::Action;
use derisk_words::t;

/// Something pressed in the palette.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Press {
    /// The next row.
    Down,
    /// The row before.
    Up,
    /// The picked row, or the request.
    Enter,
    /// Backspace with nothing typed: back from the conversation, or from
    /// the group that is open.
    Back,
    /// The arrow that opens the picked row's group.
    Open,
    /// The row with this key ([`Entry::key`]).
    Row(String),
    /// The × of the notification whose row has this key.
    Dismiss(String),
    /// "Dismiss all" over the notifications.
    DismissAll,
    /// "New" over the conversation.
    Clear,
    /// "Stop" over the language model's request.
    Stop,
    /// Whether the model may do the step it asks about.
    Allow(bool),
}

impl Prompt {
    /// Closes the palette.
    pub const CLOSE: Action = Action::Palette {
        visible: Some(false),
    };

    /// Does what was pressed. Returns what the shell has to do.
    pub fn press(&mut self, press: Press, shell: &Shell) -> Vec<Action> {
        match press {
            Press::Down | Press::Up => self.step(press == Press::Down, shell),
            Press::Back if self.chat => {
                self.chat = false;
                self.message = None;
            }
            Press::Back => self.leave(shell),
            Press::Open => {
                let picked = self.rows(shell).into_iter().nth(self.selected());
                if let Some(group) = picked.and_then(|row| row.group) {
                    self.enter(group, shell);
                }
            }
            Press::Clear => self.clear(shell),
            Press::Stop => self.for_model.stop = true,
            Press::Allow(allow) => self.allow(allow, shell),
            Press::Enter if self.chat => return self.send(shell),
            Press::Enter => {
                let mut rows = self.rows(shell);
                if self.selected() < rows.len() {
                    return self.run(rows.swap_remove(self.selected()), shell);
                }
            }
            Press::Row(key) => {
                let row = self.rows(shell).into_iter().find(|row| row.key() == key);
                return row.map_or_else(Vec::new, |row| self.run(row, shell));
            }
            Press::Dismiss(key) => {
                let rows = self.rows(shell);
                let order = rows.iter().find(|row| row.key() == key);
                let Some(Order::Open { id }) = order.and_then(Entry::order) else {
                    return Vec::new();
                };
                // The last of a group leaves nothing to list.
                if self.query.is_empty() && rows.len() == 1 {
                    self.leave(shell);
                }
                return vec![Order::Dismiss { id }.action()];
            }
            Press::DismissAll => {
                self.leave(shell);
                return vec![Order::DismissAll.action()];
            }
        }
        Vec::new()
    }

    fn step(&mut self, down: bool, shell: &Shell) {
        let rows = self.rows(shell).len();
        if rows > 0 {
            let step = if down { 1 } else { rows - 1 };
            self.picked = Pick::At((self.selected() + step) % rows);
        }
    }

    fn run(&mut self, entry: Entry, shell: &Shell) -> Vec<Action> {
        if let Some(group) = entry.group {
            self.enter(group, shell);
            return Vec::new();
        }
        let offers_model = shell.model.is_some();
        if entry.actions.is_empty() && !(entry.category == Category::Ask && offers_model) {
            // The assistant did not understand; say why and keep the text.
            self.message = Some(entry.detail).filter(|why| !why.is_empty());
            return Vec::new();
        }
        let again = t!(
            "Press Enter again to %{title}.",
            title = entry.title.to_lowercase()
        );
        if entry.confirm && !self.confirmed(entry.key(), again) {
            return Vec::new();
        }
        if entry.category == Category::Ask {
            // Requests run in the conversation, which stays open to show
            // their progress.
            let text = palette::scope(&self.query).1.to_owned();
            let actions = self.ask(&entry, text, shell);
            self.chat = true;
            return actions;
        }
        if entry.category != Category::Notification {
            self.history.record(&entry);
        }
        let mut actions = entry.actions;
        let leaves = Self::leaves_overview(&actions, shell);
        actions.push(Self::CLOSE);
        actions.extend(leaves);
        actions
    }

    /// Whether `what` was pressed for the second time; `again` says what
    /// that will do.
    pub(super) fn confirmed(&mut self, what: String, again: String) -> bool {
        if self.armed.as_ref() == Some(&what) {
            return true;
        }
        self.armed = Some(what);
        self.message = Some(again);
        false
    }

    /// Gets the overview out of the way so results are visible, unless
    /// `actions` are about the overview itself.
    pub(super) fn leaves_overview(actions: &[Action], shell: &Shell) -> Option<Action> {
        let about = |action: &Action| matches!(action, Action::Overview { .. });
        let leaves = shell.overview_visible() && !actions.iter().any(about);
        leaves.then_some(Action::Overview {
            visible: Some(false),
        })
    }
}
