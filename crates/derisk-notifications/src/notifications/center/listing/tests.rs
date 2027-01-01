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
    let line = Center::line(&"é ".repeat(Room::Text as usize));
    assert_eq!(line.chars().count(), Room::Text as usize + 1);
    assert!(line.ends_with('…'));
}
