//! What is kept once it left the screen.

use std::time::{Duration, Instant};

use derisk_actions::action::Action;
use derisk_shell::notification_stack::{
    Hint, Incoming, Invoked, Stack,
    centre::{Most, Order},
};

use crate::{hints, incoming};

/// A stack whose clock runs out for what it holds.
struct Late {
    stack: Stack,
    now: Instant,
}

impl Late {
    fn new() -> Self {
        Self {
            stack: Stack::default(),
            now: Instant::now(),
        }
    }

    /// Takes in `incoming` and lets its time run out.
    fn past(&mut self, incoming: Incoming) -> u32 {
        let id = self.stack.notify(incoming, self.now);
        self.now += Duration::from_mins(1);
        self.stack.expire(self.now);
        id
    }

    fn shown(&self) -> Vec<u32> {
        self.stack.shown(true).map(|n| n.id).collect()
    }

    fn all(&self) -> Vec<u32> {
        self.stack.all().map(|n| n.id).collect()
    }
}

#[test]
fn past_ones_are_listed_and_still_act() {
    let mut late = Late::new();
    let chat = Incoming {
        actions: ["default", "Open"].map(String::from).into(),
        ..incoming("chat", -1)
    };
    let chat = late.past(chat);
    let other = late.past(incoming("other", -1));
    assert_eq!(late.shown(), [0; 0]);
    assert_eq!(late.all(), [other, chat]);
    assert_eq!(late.stack.invoke(chat, "default"), Some(Invoked::Closed));
    assert_eq!(late.all(), [other]);
}

#[test]
fn transient_ones_and_the_oldest_are_not_kept() {
    let mut late = Late::new();
    let transient = Incoming {
        hints: hints(&[("transient", Hint::Bool(true))]),
        ..incoming("volume", -1)
    };
    let id = late.stack.notify(transient, late.now);
    assert_eq!(late.stack.expire(late.now + Duration::from_mins(1)), [id]);
    assert!(late.stack.is_empty());

    let first = late.past(incoming("first", -1));
    let pinned = late.stack.notify(incoming("pinned", 0), late.now);
    for _ in 1..Most::Past as usize {
        late.past(incoming("more", -1));
    }
    assert!(late.stack.get(first).is_some());
    let id = late.stack.notify(incoming("last", 1), late.now);
    assert_eq!(
        late.stack.expire(late.now + Duration::from_mins(1)),
        [first]
    );
    assert!(late.stack.get(id).is_some() && late.stack.get(pinned).is_some());
}

#[test]
fn recalling_or_replacing_one_shows_its_card_again() {
    let mut late = Late::new();
    let old = late.past(incoming("old", -1));
    let new = late.past(incoming("new", -1));
    late.stack.recall(old);
    // It stays, also while do not disturb hides the rest.
    late.now += Duration::from_hours(1);
    assert_eq!(late.stack.expire(late.now), [0; 0]);
    assert_eq!(late.shown(), [old]);

    let replacing = Incoming {
        replaces_id: new,
        ..incoming("newer", 0)
    };
    assert_eq!(late.stack.notify(replacing, late.now), new);
    assert_eq!(late.shown(), [new, old]);
}

#[test]
fn the_revision_follows_what_is_listed() {
    let mut late = Late::new();
    let mut seen = late.stack.revision();
    let mut changed = |stack: &Stack| std::mem::replace(&mut seen, stack.revision()) != seen;
    let id = late.past(incoming("a", -1));
    assert!(changed(&late.stack));
    late.stack.expire(late.now);
    late.stack.hold(id, late.now);
    assert!(!changed(&late.stack));
    late.stack.disarm(id);
    assert!(changed(&late.stack));
}

#[test]
fn orders_are_palette_commands() {
    for order in [
        Order::Open { id: 3 },
        Order::Dismiss { id: 3 },
        Order::DismissAll,
    ] {
        assert_eq!(Order::of(&order.action()), Some(order));
    }
    assert_eq!(Order::of(&Action::Palette { visible: None }), None);
}
