//! Desktop notifications: what apps asked the shell to show through the
//! freedesktop Desktop Notifications spec (1.2), and which of them are on
//! screen.
//!
//! `derisk session` owns `org.freedesktop.Notifications` on the session bus
//! (the binary's `notifications` module); every call it takes lands here,
//! in a [`Stack`] the compositor thread keeps, and `derisk_shell_ui::ui` draws the
//! cards [`Stack::shown`] picks. Nothing here talks D-Bus or draws, so the
//! rules the spec sets (ids, replacing in place, expiry, actions) are tested
//! without a bus or a compositor.
//!
//! ```
//! use std::time::{Duration, Instant};
//! use derisk_shell::notification_stack::{Incoming, Reason, Stack};
//!
//! let mut stack = Stack::default();
//! let now = Instant::now();
//! let download = Incoming {
//!     app_name: "Danube".into(),
//!     summary: "report.pdf".into(),
//!     actions: vec!["cancel".into(), "Cancel".into()],
//!     expire_timeout: 0,
//!     ..Incoming::default()
//! };
//! let id = stack.notify(download.clone(), now);
//! // Updating the progress keeps the same card.
//! let again = stack.notify(Incoming { replaces_id: id, ..download }, now);
//! assert_eq!(again, id);
//! // It never expires; the app closes it when the download is done.
//! assert!(stack.expire(now + Duration::from_secs(3600)).is_empty());
//! assert_eq!(stack.close(id, Reason::Closed), Some(Reason::Closed));
//! ```

mod hints;
mod notification;

use std::time::{Duration, Instant};

pub use hints::{Hint, Hints, Urgency};
pub use notification::{
    Action, DEFAULT_ACTION, DEFAULT_TIMEOUT, Incoming, Invoked, MAX_TEXT, Notification, Reason,
    expiry,
};

use notification::{actions, capped};

/// How many cards are on screen at once. More would run down a laptop's
/// screen; the rest wait their turn behind them, still counting down.
pub const MAX_SHOWN: usize = 5;

/// How long a card stays after the pointer leaves it, when its time ran
/// out while the person was reading it.
pub const HOLD: Duration = Duration::from_secs(2);

/// Every notification the session holds, oldest first.
#[derive(Debug)]
pub struct Stack {
    next: u32,
    list: Vec<Notification>,
}

impl Default for Stack {
    fn default() -> Self {
        // 0 means "a new one" in `replaces_id`, so ids start at 1.
        Self {
            next: 1,
            list: Vec::new(),
        }
    }
}

impl Stack {
    /// Takes a `Notify` call at `now` and returns its id. A known
    /// `replaces_id` is updated in place: same id, same place in the stack
    /// (and so no new banner), its time counted again from now. An unknown
    /// one (closed meanwhile, or from before a restart) is a new
    /// notification with a new id, since ids are never reused.
    pub fn notify(&mut self, incoming: Incoming, now: Instant) -> u32 {
        let (buttons, default_action) = actions(&incoming.actions);
        let expires = expiry(incoming.expire_timeout, &incoming.hints, now);
        let replaced = (incoming.replaces_id != 0)
            .then(|| self.list.iter_mut().find(|n| n.id == incoming.replaces_id))
            .flatten();
        let id = if let Some(n) = &replaced {
            n.id
        } else {
            let id = self.next;
            // Four billion notifications in one session would wrap; 0
            // is still skipped then.
            self.next = self.next.checked_add(1).unwrap_or(1);
            id
        };
        let notification = Notification {
            id,
            app_name: incoming.app_name,
            app_icon: incoming.app_icon,
            summary: capped(incoming.summary),
            body: capped(incoming.body),
            actions: buttons,
            default_action,
            hints: incoming.hints,
            expires,
        };
        match replaced {
            Some(slot) => *slot = notification,
            None => self.list.push(notification),
        }
        id
    }

    /// The notification `id`, if it is still here.
    #[must_use]
    pub fn get(&self, id: u32) -> Option<&Notification> {
        self.list.iter().find(|n| n.id == id)
    }

    /// Removes `id` and returns `reason`, or `None` when it was not here
    /// (closed already, so no second `NotificationClosed` goes out).
    pub fn close(&mut self, id: u32, reason: Reason) -> Option<Reason> {
        let before = self.list.len();
        self.list.retain(|n| n.id != id);
        (self.list.len() != before).then_some(reason)
    }

    /// The person invoked action `key` of `id` (the `default` one by
    /// clicking the card). `None` when there is no such notification or
    /// action, so nothing is sent for a stale click.
    pub fn invoke(&mut self, id: u32, key: &str) -> Option<Invoked> {
        let n = self.get(id)?;
        let known = if key == DEFAULT_ACTION {
            n.default_action
        } else {
            n.actions.iter().any(|a| a.key == key)
        };
        if !known {
            return None;
        }
        if n.hints.resident {
            return Some(Invoked::Kept);
        }
        self.close(id, Reason::Dismissed);
        Some(Invoked::Closed)
    }

    /// Removes the notifications whose time ran out by `now`, returning
    /// their ids for `NotificationClosed`. Ones do not disturb hides
    /// expire too, rather than piling up out of sight.
    pub fn expire(&mut self, now: Instant) -> Vec<u32> {
        let mut gone = Vec::new();
        self.list.retain(|n| {
            let expired = n.expires.is_some_and(|at| at <= now);
            if expired {
                gone.push(n.id);
            }
            !expired
        });
        gone
    }

    /// When the next notification expires, for waking up then.
    #[must_use]
    pub fn next_expiry(&self) -> Option<Instant> {
        self.list.iter().filter_map(|n| n.expires).min()
    }

    /// The pointer is on `id`'s card: it does not expire out from under the
    /// person reading it, nor until [`HOLD`] after they move away.
    pub fn hold(&mut self, id: u32, now: Instant) {
        if let Some(at) = self
            .list
            .iter_mut()
            .find(|n| n.id == id)
            .and_then(|n| n.expires.as_mut())
        {
            *at = (*at).max(now + HOLD);
        }
    }

    /// The cards to draw, newest first, at most [`MAX_SHOWN`]: every one
    /// whose [`Notification::banner`] holds.
    pub fn shown(&self, do_not_disturb: bool) -> impl Iterator<Item = &Notification> {
        self.list
            .iter()
            .rev()
            .filter(move |n| n.banner(do_not_disturb))
            .take(MAX_SHOWN)
    }

    /// How many notifications there are, shown or not.
    #[must_use]
    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// Whether there are none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
}
