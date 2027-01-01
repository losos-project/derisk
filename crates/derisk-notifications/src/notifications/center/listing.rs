//! The notifications as the palette's `notifications` plugin reads them.

use derisk_shell::notification_stack::{Notification, centre::Most};
use derisk_time::Clock;
use derisk_words::t;
use serde_json::{Value, json};

use super::{Center, Sender};

/// How much a row has room for.
enum Room {
    /// Characters of a title, or of a body.
    Text = 200,
}

impl Center {
    /// The registration for the palette, newest first, as of `today`. `name`
    /// says who sent one. While someone else may be looking they are
    /// `covered`: there are as many, and none says what it is about.
    pub fn listing(
        &self,
        today: &Clock,
        covered: bool,
        name: impl Fn(&Notification) -> String,
    ) -> Value {
        let rows = self.stack.all().take(Most::Past as usize).map(|n| {
            if covered {
                let title = t!("Hidden while someone else may be looking");
                return json!({"id": n.id, "title": title});
            }
            let app = name(n);
            let (title, app) = match Self::line(&n.summary) {
                title if title.is_empty() => (Self::line(&app), String::new()),
                title => (title, Self::line(&app)),
            };
            let when = self.arrived.get(&n.id).map(|at| Self::when(at, today));
            let parts = [when.unwrap_or_default(), app, Self::line(&n.body)];
            let parts: Vec<_> = parts.into_iter().filter(|part| !part.is_empty()).collect();
            json!({"id": n.id, "title": title, "detail": parts.join(" · ")})
        });
        json!({"notifications": rows.collect::<Vec<_>>()})
    }

    /// The app that sent `id`, by its ID. A sandboxed one cannot name
    /// another.
    #[must_use]
    pub fn app(&self, id: u32) -> Option<&str> {
        match self.senders.get(&id) {
            Some(Sender::App(app)) => Some(app),
            _ => self.stack.get(id)?.hints.desktop_entry.as_deref(),
        }
    }

    /// The time, and the day unless that is `today`.
    fn when(at: &Clock, today: &Clock) -> String {
        let day = |clock: &Clock| (clock.year, clock.month, clock.day);
        if day(at) == day(today) {
            at.time_label()
        } else {
            format!("{} {}", at.date_label(), at.time_label())
        }
    }

    /// `text` on one line, as long as a row has room for.
    fn line(text: &str) -> String {
        let words: Vec<_> = text.split_whitespace().collect();
        let line = words.join(" ");
        match line.char_indices().nth(Room::Text as usize) {
            Some((end, _)) => format!("{}…", &line[..end]),
            None => line,
        }
    }
}

#[cfg(test)]
mod tests;
