//! When a notification's time runs out, and what puts that off.

use std::time::{Duration, Instant};

use derisk_shell::notification_stack::{
    DEFAULT_TIMEOUT, HOLD, Hint, Hints, Incoming, Stack, Stay, Urgency, expiry,
};

use crate::{hints, incoming};

#[test]
fn expiry_follows_the_timeout_and_urgency() {
    let now = Instant::now();
    let normal = Hints::default();
    assert_eq!(expiry(-1, &normal, now), Some(now + DEFAULT_TIMEOUT));
    assert_eq!(expiry(-30, &normal, now), Some(now + DEFAULT_TIMEOUT));
    assert_eq!(expiry(0, &normal, now), None);
    assert_eq!(
        expiry(1500, &normal, now),
        Some(now + Duration::from_millis(1500))
    );
    let critical = Hints {
        urgency: Urgency::Critical,
        ..Hints::default()
    };
    assert_eq!(expiry(1500, &critical, now), None);
    assert_eq!(expiry(-1, &critical, now), None);
    let transient = Hints {
        transient: true,
        ..Hints::default()
    };
    assert_eq!(expiry(0, &transient, now), Some(now + DEFAULT_TIMEOUT));
    let both = Hints {
        transient: true,
        ..critical
    };
    assert_eq!(expiry(0, &both, now), None);
}

#[test]
fn replacing_restarts_the_clock() {
    let mut stack = Stack::default();
    let t0 = Instant::now();
    let id = stack.notify(incoming("a", 1000), t0);
    let t1 = t0 + Duration::from_millis(800);
    let replacing = Incoming {
        replaces_id: id,
        ..incoming("a", 1000)
    };
    stack.notify(replacing, t1);
    stack.expire(t0 + Duration::from_millis(1200));
    assert_ne!(stack.get(id).unwrap().stay, Stay::Past);
    stack.expire(t1 + Duration::from_secs(1));
    assert_eq!(stack.get(id).unwrap().stay, Stay::Past);
}

#[test]
fn expired_ones_leave_the_screen_and_persistent_ones_stay() {
    let mut stack = Stack::default();
    let now = Instant::now();
    let quick = stack.notify(incoming("quick", 100), now);
    let default = stack.notify(incoming("default", -1), now);
    let forever = stack.notify(incoming("forever", 0), now);
    let critical = Incoming {
        hints: hints(&[("urgency", Hint::Int(2))]),
        ..incoming("critical", 100)
    };
    let critical = stack.notify(critical, now);
    assert_eq!(stack.next_expiry(), Some(now + Duration::from_millis(100)));
    let mut left = |after| {
        assert_eq!(stack.expire(now + after), [0; 0]);
        stack.shown(false).map(|n| n.id).collect::<Vec<u32>>()
    };
    let soon = Duration::from_millis(100);
    assert_eq!(left(soon), [critical, forever, default]);
    assert_eq!(left(DEFAULT_TIMEOUT), [critical, forever]);
    assert_eq!(left(Duration::from_hours(24)), [critical, forever]);
    assert_eq!(stack.get(quick).unwrap().stay, Stay::Past);
    assert_eq!(stack.next_expiry(), None);
}

#[test]
fn holding_a_card_keeps_it() {
    let mut stack = Stack::default();
    let now = Instant::now();
    let id = stack.notify(incoming("a", 1000), now);
    let later = now + Duration::from_millis(900);
    stack.hold(id, later);
    stack.expire(now + Duration::from_secs(1));
    assert_ne!(stack.get(id).unwrap().stay, Stay::Past);
    stack.expire(later + HOLD);
    assert_eq!(stack.get(id).unwrap().stay, Stay::Past);
    // A persistent one stays persistent.
    let forever = stack.notify(incoming("b", 0), now);
    stack.hold(forever, now);
    assert!(stack.get(forever).unwrap().persistent());
}
