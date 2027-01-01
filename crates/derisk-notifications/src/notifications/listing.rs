//! The notifications as the palette's `notifications` plugin reads them.

use derisk_shell::notification_stack::{Notification, Stack};
use derisk_time::Clock;
use derisk_words::t;
use serde_json::{Value, json};

use super::{Center, sender::Sender};

impl Center {
    /// How many characters of a title or a body a row has room for.
    const ROW: usize = 200;

    /// The registration for the palette, newest first, as of `today`. `name`
    /// says who sent one. While someone else may be looking they are
    /// `covered`: there are as many, and none says what it is about.
    pub fn listing(
        &self,
        today: &Clock,
        covered: bool,
        name: impl Fn(&Notification) -> String,
    ) -> Value {
        let rows = self.stack.all().take(Stack::MOST_PAST).map(|n| {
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
        match line.char_indices().nth(Self::ROW) {
            Some((end, _)) => format!("{}…", &line[..end]),
            None => line,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use derisk_shell::notification_stack::Incoming;

    use super::*;

    #[test]
    fn a_row_says_when_who_and_what() {
        let mut center = Center::default();
        let now = Instant::now();
        let mail = |summary: &str| Incoming {
            app_name: "Mail".into(),
            summary: summary.into(),
            body: "At noon,\n  downstairs".into(),
            ..Incoming::default()
        };
        let old = center.notify(mail(""), now);
        let new = center.notify(mail("Lunch?"), now);
        let today = Clock::from_unix(1_798_804_800, 0);
        center
            .arrived
            .insert(old, Clock::from_unix(1_798_700_000, 0));
        center.arrived.insert(new, today);

        let name = |n: &Notification| n.app_name.clone();
        let listed = center.listing(&today, false, name);
        let rows = [
            json!({"id": new, "title": "Lunch?", "detail": "12:00 · Mail · At noon, downstairs"}),
            json!({"id": old, "title": "Mail", "detail": "Thu 31 Dec 06:53 · At noon, downstairs"}),
        ];
        assert_eq!(listed, json!({"notifications": rows}));

        let covered = center.listing(&today, true, name).to_string();
        assert!(!covered.contains("Lunch") && !covered.contains("noon"));
    }

    #[test]
    fn a_sandboxed_app_is_who_it_is() {
        let mut center = Center::default();
        let mut claims = Incoming::default();
        claims.hints.desktop_entry = Some("org.bank".into());
        let now = Instant::now();
        let sender = Sender::App("org.game".into());
        let game = center.notify_from(sender, claims.clone(), now);
        let host = center.notify_from(Sender::Host, claims, now);
        assert_eq!(center.app(game), Some("org.game"));
        assert_eq!(center.app(host), Some("org.bank"));
    }

    #[test]
    fn a_long_text_is_cut_at_a_character() {
        let line = Center::line(&"é ".repeat(Center::ROW));
        assert_eq!(line.chars().count(), Center::ROW + 1);
        assert!(line.ends_with('…'));
    }
}
