use std::{
    thread,
    time::{Duration, Instant},
};

use super::AppUpdates;

#[test]
fn an_app_from_two_places_is_one_update() {
    assert_eq!(AppUpdates::count("org.a\norg.b\n\norg.a\n"), 2);
    assert_eq!(AppUpdates::count(""), 0);
}

#[test]
fn a_slow_answer_keeps_nobody_waiting() {
    let slow = Duration::from_millis(300);
    let mut updates = AppUpdates::new(|| {
        thread::sleep(Duration::from_millis(300));
        Some(2)
    });
    let start = Instant::now();
    assert_eq!(updates.latest(), None);
    assert!(start.elapsed() < slow);
    while updates.latest().is_none() {
        assert!(start.elapsed() < Duration::from_secs(30), "never counted");
        thread::sleep(Duration::from_millis(10));
    }
    assert!(start.elapsed() >= slow);
    assert_eq!(updates.latest(), Some(2));
}
