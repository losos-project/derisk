//! The session's notifications, and what the bus hears of them.

use std::{collections::HashMap, time::Instant};

use derisk_shell::notification_stack::{Incoming, Invoked, Reason, Stack};
use derisk_shell_ui::ui::NotificationInput;
use derisk_time::Clock;
use tokio::sync::mpsc;

mod listing;

use super::sender::Sender;

/// What the session tells the bus.
#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    /// The person invoked this action of this notification.
    ActionInvoked(u32, String),
    /// This notification closed, for this reason.
    Closed(u32, Reason),
}

/// The session's notifications, and where what happens to them goes.
#[derive(Default)]
pub struct Center {
    pub(super) stack: Stack,
    /// Who sent each notification that came over the bus.
    pub(super) senders: HashMap<u32, Sender>,
    /// The name on the bus of who hears of each one's actions.
    names: HashMap<u32, String>,
    /// When each came in.
    arrived: HashMap<u32, Clock>,
    /// To the D-Bus thread, once it owns the name.
    pub(super) events: Option<mpsc::UnboundedSender<Event>>,
}

impl Center {
    /// The notifications, for drawing.
    #[must_use]
    pub fn stack(&self) -> &Stack {
        &self.stack
    }

    /// Shows a notification an app sent, or the shell itself, such as where
    /// a screenshot was saved.
    pub fn notify(&mut self, incoming: Incoming, now: Instant) -> u32 {
        let id = self.stack.notify(incoming, now);
        let stack = &self.stack;
        self.arrived.retain(|id, _| stack.get(*id).is_some());
        self.arrived.insert(id, Clock::now_local());
        id
    }

    /// Puts the card of `id` on screen again.
    pub fn recall(&mut self, id: u32) {
        self.stack.recall(id);
    }

    /// Dismisses every notification.
    pub fn clear(&mut self) {
        let ids: Vec<u32> = self.stack.all().map(|n| n.id).collect();
        for id in ids {
            self.close(id, Reason::Dismissed);
        }
    }

    /// Closes `id` for `reason`, telling the app unless it was gone.
    pub fn close(&mut self, id: u32, reason: Reason) {
        if let Some(reason) = self.stack.close(id, reason) {
            self.send(Event::Closed(id, reason));
        }
    }

    /// Takes what ran out of time by `now` off the screen, and tells the
    /// apps of those that are not kept.
    pub fn expire(&mut self, now: Instant) {
        for id in self.stack.expire(now) {
            self.send(Event::Closed(id, Reason::Expired));
        }
    }

    /// Acts on what the person did to a card.
    pub fn input(&mut self, input: NotificationInput, now: Instant) {
        match input {
            NotificationInput::Action(id, key) => {
                let Some(invoked) = self.stack.invoke(id, &key) else {
                    return;
                };
                self.send(Event::ActionInvoked(id, key));
                // The spec leaves closing to the server; one that is not
                // resident has done its job once acted on.
                if invoked == Invoked::Closed {
                    self.send(Event::Closed(id, Reason::Dismissed));
                }
            }
            NotificationInput::Dismiss(id) => self.close(id, Reason::Dismissed),
            NotificationInput::Hover(id) => self.stack.hold(id, now),
        }
    }

    /// Remembers that the program called `name` on the bus hears of `id`.
    pub(super) fn heard_by(&mut self, id: u32, name: String) {
        let stack = &self.stack;
        self.names.retain(|id, _| stack.get(*id).is_some());
        self.names.insert(id, name);
    }

    /// The program called `name` left the bus: nobody hears of what is done
    /// to its notifications any more, so they have no actions.
    pub(super) fn left(&mut self, name: &str) {
        let stack = &mut self.stack;
        self.names.retain(|id, known| {
            let gone = known == name;
            if gone {
                stack.disarm(*id);
            }
            !gone
        });
    }

    fn send(&self, event: Event) {
        if let Some(events) = &self.events {
            let _ = events.send(event);
        }
    }
}

#[cfg(test)]
mod tests;
