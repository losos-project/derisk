//! The session's notifications, and what the bus hears of them.

use std::{collections::HashMap, time::Instant};

use derisk_shell::notification_stack::{Incoming, Invoked, Reason, Stack};
use derisk_shell_ui::ui::NotificationInput;
use tokio::sync::mpsc;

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
        self.stack.notify(incoming, now)
    }

    /// Closes `id` for `reason`, telling the app unless it was gone.
    pub fn close(&mut self, id: u32, reason: Reason) {
        if let Some(reason) = self.stack.close(id, reason) {
            self.send(Event::Closed(id, reason));
        }
    }

    /// Closes what ran out of time by `now`.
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

    fn send(&self, event: Event) {
        if let Some(events) = &self.events {
            let _ = events.send(event);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use derisk_shell::notification_stack::Hints;

    use super::*;

    /// A center with its events on a channel, as the session has it.
    fn center() -> (Center, mpsc::UnboundedReceiver<Event>) {
        let (events, received) = mpsc::unbounded_channel();
        let center = Center {
            events: Some(events),
            ..Center::default()
        };
        (center, received)
    }

    fn incoming(actions: &[&str], resident: bool) -> Incoming {
        Incoming {
            summary: "report.pdf".into(),
            actions: actions.iter().map(|a| (*a).to_owned()).collect(),
            hints: Hints {
                resident,
                ..Hints::default()
            },
            expire_timeout: 0,
            ..Incoming::default()
        }
    }

    fn drain(received: &mut mpsc::UnboundedReceiver<Event>) -> Vec<Event> {
        std::iter::from_fn(|| received.try_recv().ok()).collect()
    }

    #[test]
    fn what_the_person_does_reaches_the_app() {
        let (mut center, mut received) = center();
        let now = Instant::now();
        let id = center.notify(incoming(&["cancel", "Cancel"], false), now);
        center.input(NotificationInput::Action(id, "cancel".into()), now);
        assert_eq!(
            drain(&mut received),
            [
                Event::ActionInvoked(id, "cancel".into()),
                Event::Closed(id, Reason::Dismissed)
            ]
        );
        // The card is gone: a second click sends nothing.
        center.input(NotificationInput::Action(id, "cancel".into()), now);
        assert_eq!(drain(&mut received).len(), 0);

        let resident = center.notify(incoming(&["pause", "Pause"], true), now);
        center.input(NotificationInput::Action(resident, "pause".into()), now);
        assert_eq!(
            drain(&mut received),
            [Event::ActionInvoked(resident, "pause".into())]
        );
        center.input(NotificationInput::Dismiss(resident), now);
        center.close(resident, Reason::Closed);
        assert_eq!(
            drain(&mut received),
            [Event::Closed(resident, Reason::Dismissed)]
        );
    }

    #[test]
    fn expiring_reports_reason_one() {
        let (mut center, mut received) = center();
        let now = Instant::now();
        let id = center.notify(
            Incoming {
                expire_timeout: -1,
                ..incoming(&[], false)
            },
            now,
        );
        center.expire(now + Duration::from_mins(1));
        assert_eq!(drain(&mut received), [Event::Closed(id, Reason::Expired)]);
    }
}
