//! What the apps hear of what is done to their notifications.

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
fn only_a_transient_one_closes_when_its_time_runs_out() {
    let (mut center, mut received) = center();
    let now = Instant::now();
    let mut quick = Incoming {
        expire_timeout: -1,
        ..incoming(&["default", "Open"], false)
    };
    let kept = center.notify(quick.clone(), now);
    quick.hints.transient = true;
    let transient = center.notify(quick, now);
    center.expire(now + Duration::from_mins(1));
    let closed = Event::Closed(transient, Reason::Expired);
    assert_eq!(drain(&mut received), [closed]);

    // Its app still hears that it was opened, and only then that it
    // closed.
    center.input(NotificationInput::Action(kept, "default".into()), now);
    assert_eq!(
        drain(&mut received),
        [
            Event::ActionInvoked(kept, "default".into()),
            Event::Closed(kept, Reason::Dismissed)
        ]
    );
}

#[test]
fn clearing_tells_every_app() {
    let (mut center, mut received) = center();
    let now = Instant::now();
    let ids = [(); 2].map(|()| center.notify(incoming(&[], true), now));
    center.clear();
    assert!(center.stack().is_empty());
    let closed = |id| Event::Closed(id, Reason::Dismissed);
    assert_eq!(drain(&mut received), [closed(ids[1]), closed(ids[0])]);
}
