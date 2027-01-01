//! The notifications apps send, and which of them are on screen.

mod centre;
mod expiry;
mod hints;

use std::time::Instant;

use derisk_shell::notification_stack::{Hint, Hints, Incoming, Invoked, MAX_TEXT, Reason, Stack};

fn hints(pairs: &[(&str, Hint)]) -> Hints {
    Hints::parse(pairs.iter().map(|(k, v)| (*k, v)))
}

fn incoming(summary: &str, timeout: i32) -> Incoming {
    Incoming {
        app_name: "test".into(),
        summary: summary.into(),
        expire_timeout: timeout,
        ..Incoming::default()
    }
}

#[test]
fn ids_start_at_one_and_are_never_reused() {
    let mut stack = Stack::default();
    let now = Instant::now();
    let a = stack.notify(incoming("a", -1), now);
    let b = stack.notify(incoming("b", -1), now);
    assert_eq!((a, b), (1, 2));
    stack.close(b, Reason::Closed);
    assert_eq!(stack.notify(incoming("c", -1), now), 3);
    // Replacing one that is gone is a new notification.
    let replacing = Incoming {
        replaces_id: b,
        ..incoming("d", -1)
    };
    assert_eq!(stack.notify(replacing, now), 4);
}

#[test]
fn replacing_updates_in_place() {
    let mut stack = Stack::default();
    let now = Instant::now();
    let download = stack.notify(incoming("download", 0), now);
    let other = stack.notify(incoming("other", 0), now);
    let update = Incoming {
        replaces_id: download,
        body: "50%".into(),
        hints: hints(&[("value", Hint::Int(50))]),
        ..incoming("download", 0)
    };
    assert_eq!(stack.notify(update, now), download);
    assert_eq!(stack.len(), 2);
    let order: Vec<u32> = stack.shown(false).map(|n| n.id).collect();
    // Still under the newer one: it kept its place.
    assert_eq!(order, [other, download]);
    let n = stack.get(download).unwrap();
    assert_eq!((n.body.as_str(), n.hints.value), ("50%", Some(50)));
}

#[test]
fn closing_twice_reports_once() {
    let mut stack = Stack::default();
    let id = stack.notify(incoming("a", 0), Instant::now());
    assert_eq!(stack.close(id, Reason::Dismissed), Some(Reason::Dismissed));
    assert_eq!(stack.close(id, Reason::Closed), None);
    assert!(stack.is_empty());
}

#[test]
fn actions_and_the_default_one() {
    let mut stack = Stack::default();
    let now = Instant::now();
    let with = |resident: bool| Incoming {
        actions: ["default", "Open", "cancel", "Cancel", "retry", "", "odd"]
            .map(String::from)
            .to_vec(),
        hints: Hints {
            resident,
            ..Hints::default()
        },
        ..incoming("download", 0)
    };
    let id = stack.notify(with(false), now);
    let n = stack.get(id).unwrap();
    assert!(n.default_action);
    let labels: Vec<(&str, &str)> = n
        .actions
        .iter()
        .map(|a| (a.key.as_str(), a.label.as_str()))
        .collect();
    // `default` is the card, an empty label reads as its key, and the
    // key left without a label is dropped.
    assert_eq!(labels, [("cancel", "Cancel"), ("retry", "retry")]);
    assert_eq!(stack.invoke(id, "nonsense"), None);
    assert_eq!(stack.invoke(id, "cancel"), Some(Invoked::Closed));
    assert!(stack.get(id).is_none());
    assert_eq!(stack.invoke(id, "cancel"), None);

    let resident = stack.notify(with(true), now);
    assert_eq!(stack.invoke(resident, "default"), Some(Invoked::Kept));
    assert!(stack.get(resident).is_some());

    let plain = stack.notify(incoming("no default", 0), now);
    assert_eq!(stack.invoke(plain, "default"), None);
}

#[test]
fn do_not_disturb_hides_only_banners_that_would_go() {
    let mut stack = Stack::default();
    let now = Instant::now();
    let transient = stack.notify(incoming("chat", -1), now);
    let download = stack.notify(incoming("download", 0), now);
    let critical = Incoming {
        hints: hints(&[("urgency", Hint::Int(2))]),
        ..incoming("battery", -1)
    };
    let critical = stack.notify(critical, now);
    let quiet: Vec<u32> = stack.shown(true).map(|n| n.id).collect();
    assert_eq!(quiet, [critical, download]);
    let all: Vec<u32> = stack.shown(false).map(|n| n.id).collect();
    assert_eq!(all, [critical, download, transient]);
}

#[test]
fn long_text_is_cut_at_a_character() {
    let mut stack = Stack::default();
    let body = "é".repeat(MAX_TEXT);
    let id = stack.notify(
        Incoming {
            body,
            ..incoming("long", 0)
        },
        Instant::now(),
    );
    let kept = &stack.get(id).unwrap().body;
    assert_eq!(kept.len(), MAX_TEXT);
    assert!(kept.chars().all(|c| c == 'é'));
}

#[test]
fn at_most_five_are_shown_newest_first() {
    let mut stack = Stack::default();
    let now = Instant::now();
    for i in 0..8 {
        stack.notify(incoming(&i.to_string(), 0), now);
    }
    let shown: Vec<u32> = stack.shown(false).map(|n| n.id).collect();
    assert_eq!(shown, [8, 7, 6, 5, 4]);
    assert_eq!(stack.len(), 8);
}
