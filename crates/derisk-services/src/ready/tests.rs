use std::time::Duration;

use super::*;

/// Ready, and a clock that goes only when told to.
struct Desk {
    ready: Ready,
    now: Instant,
}

impl Desk {
    const MAIL: &str = "mail.desktop";
    const PAINT: &str = "paint.desktop";

    fn new() -> Self {
        let now = Instant::now();
        Self {
            ready: Ready::new(now),
            now,
        }
    }

    fn after(&mut self, seconds: u64) -> &mut Self {
        self.now += Duration::from_secs(seconds);
        self
    }

    fn next(&self) -> Option<&'static str> {
        self.ready.next([Self::MAIL, Self::PAINT], self.now)
    }

    /// Opens `app` ahead of time as process `process`, which draws.
    fn drawn(&mut self, app: &str, process: u32) {
        self.ready
            .started(app, format!("app-{app}.service"), self.now);
        assert!(
            self.ready
                .claims(process, Some(&format!("app-{app}.service")))
        );
        self.ready.drew(process, self.now);
    }
}

#[test]
fn apps_are_readied_one_after_the_other_once_the_desktop_is_quiet() {
    let mut desk = Desk::new();
    assert_eq!(desk.next(), None);
    assert_eq!(desk.after(8).next(), Some(Desk::MAIL));
    desk.drawn(Desk::MAIL, 7);
    assert_eq!(desk.after(1).next(), None);
    assert_eq!(desk.ready.finished(desk.now).len(), 0);
    desk.after(1);
    assert_eq!(desk.ready.finished(desk.now), [7]);
    assert_eq!(desk.ready.finished(desk.now).len(), 0);
    assert_eq!(desk.next(), Some(Desk::PAINT));
}

#[test]
fn an_app_that_never_stops_drawing_is_frozen_too() {
    let mut desk = Desk::new();
    desk.drawn(Desk::MAIL, 7);
    for _ in 0..9 {
        desk.after(1);
        desk.ready.drew(7, desk.now);
        assert_eq!(desk.ready.finished(desk.now).len(), 0);
    }
    desk.after(1);
    desk.ready.drew(7, desk.now);
    assert_eq!(desk.ready.finished(desk.now), [7]);
}

#[test]
fn only_the_windows_of_a_readied_apps_unit_wait() {
    let mut desk = Desk::new();
    desk.drawn(Desk::MAIL, 7);
    assert!(!desk.ready.claims(8, Some("app-other.service")));
    assert!(!desk.ready.claims(9, None));
    let taken = desk.ready.take(Desk::MAIL).unwrap();
    assert_eq!((taken.process, taken.is_drawn()), (Some(7), true));
    // From then on its windows are like any other's.
    assert!(!desk.ready.claims(7, Some("app-mail.desktop.service")));
    assert!(desk.ready.take(Desk::MAIL).is_none());
}

#[test]
fn an_app_that_comes_to_nothing_is_left_alone_for_a_while() {
    let mut desk = Desk::new();
    desk.after(8);
    desk.ready
        .started(Desk::MAIL, "app-mail.service".into(), desk.now);
    assert_eq!(desk.ready.lost(desk.now, |_| true).len(), 0);
    desk.after(60);
    assert_eq!(desk.ready.lost(desk.now, |_| true).len(), 1);
    assert_eq!(desk.next(), Some(Desk::PAINT));
    // It was open, perhaps, and now it is closed.
    desk.ready.disturbed(Desk::MAIL, desk.now);
    assert_eq!(desk.next(), None);
    assert_eq!(desk.after(8).next(), Some(Desk::MAIL));
}

#[test]
fn an_app_that_ended_is_forgotten() {
    let mut desk = Desk::new();
    desk.drawn(Desk::MAIL, 7);
    desk.drawn(Desk::PAINT, 8);
    let lost = desk.ready.lost(desk.now, |process| process != 7);
    assert_eq!(lost[0].app, Desk::MAIL);
    assert_eq!(desk.ready.len(), 1);
    assert_eq!(desk.ready.beyond(0).len(), 1);
    assert_eq!(desk.ready.len(), 0);
}

#[test]
fn the_most_wanted_stay_whole_and_the_least_wanted_go_first() {
    let mut desk = Desk::new();
    for (app, process) in [("old", 5), (Desk::PAINT, 6), (Desk::MAIL, 7)] {
        desk.drawn(app, process);
    }
    let wanted = [Desk::MAIL, Desk::PAINT].map(str::to_owned);
    assert_eq!(desk.ready.sort(&wanted), 2);
    assert_eq!(desk.ready.beyond(2)[0].app, "old");
    // None is frozen yet, and what still draws needs its memory.
    assert_eq!(desk.ready.squeeze(1), None);
    desk.after(2);
    assert_eq!(desk.ready.finished(desk.now).len(), 2);
    assert_eq!(desk.ready.squeeze(1), Some(6));
    assert_eq!(desk.ready.squeeze(1), None);
}
