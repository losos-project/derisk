//! The notification centre: what is kept once it left the screen, and what
//! the person asks for in the palette, where it is listed. A notification
//! stays until the person or its app removes it, and only then does the app
//! hear that it closed: the spec's persistence. Transient ones are not kept.

use std::time::Instant;

use derisk_actions::action::Action;
use serde::{Deserialize, Serialize};

use super::{Notification, Stack, Stay};

/// How many notifications are kept.
#[derive(Clone, Copy, Debug)]
pub enum Most {
    /// Of those that left the screen.
    Past = 100,
}

impl Stack {
    /// Takes the cards whose time ran out by `now` off the screen. Returns
    /// the ids of those that are not kept, for `NotificationClosed`:
    /// transient ones, and the oldest past [`Most::Past`].
    pub fn expire(&mut self, now: Instant) -> Vec<u32> {
        let mut gone = Vec::new();
        for n in &mut self.list {
            if n.stay.until().is_some_and(|at| at <= now) {
                n.stay = Stay::Past;
                self.revision += 1;
                if n.hints.transient {
                    gone.push(n.id);
                }
            }
        }
        self.list.retain(|n| !gone.contains(&n.id));
        let past = self.list.iter().filter(|n| n.stay == Stay::Past);
        let over = past.clone().count().saturating_sub(Most::Past as usize);
        let old: Vec<u32> = past.take(over).map(|n| n.id).collect();
        self.list.retain(|n| !old.contains(&n.id));
        gone.extend(old);
        gone
    }

    /// Every notification, newest first.
    pub fn all(&self) -> impl Iterator<Item = &Notification> {
        self.list.iter().rev()
    }

    /// How many notifications there are, on screen or not.
    #[must_use]
    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// Whether there are none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// Changes when [`Stack::all`] does.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Puts the card of `id` on screen again, over the others, until the
    /// person or the app closes it.
    pub fn recall(&mut self, id: u32) {
        if let Some(n) = self.list.iter_mut().find(|n| n.id == id) {
            n.stay = Stay::Past;
        }
        self.raise(id);
        self.revision += 1;
    }

    /// Takes the actions of `id` away: the app that would hear of them left.
    pub fn disarm(&mut self, id: u32) {
        if let Some(n) = self.list.iter_mut().find(|n| n.id == id) {
            n.actions.clear();
            n.default_action = false;
            self.revision += 1;
        }
    }

    /// Makes `id` the newest and puts it on screen, if it had left that.
    pub(super) fn raise(&mut self, id: u32) {
        if let Some(at) = self
            .list
            .iter()
            .position(|n| n.id == id && n.stay == Stay::Past)
        {
            let mut n = self.list.remove(at);
            n.stay = Stay::Open;
            self.list.push(n);
        }
    }
}

/// What the person asks for in the notification centre, as the palette's
/// `notifications` plugin and the session say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Order {
    /// Do what clicking this notification does.
    Open {
        /// Which.
        id: u32,
    },
    /// Remove this notification.
    Dismiss {
        /// Which.
        id: u32,
    },
    /// Remove them all.
    DismissAll,
}

impl Order {
    /// The palette source the plugin reads; only the shell registers it.
    #[must_use]
    pub fn source() -> &'static str {
        "notifications"
    }

    /// The action that asks for it.
    #[must_use]
    pub fn action(self) -> Action {
        Action::PaletteCommand {
            source: Self::source().to_owned(),
            command: serde_json::to_value(self).unwrap_or_default(),
        }
    }

    /// What `action` asks for, if it is one of these.
    #[must_use]
    pub fn of(action: &Action) -> Option<Self> {
        match action {
            Action::PaletteCommand { source, command } if source == Self::source() => {
                Self::deserialize(command).ok()
            }
            _ => None,
        }
    }
}
