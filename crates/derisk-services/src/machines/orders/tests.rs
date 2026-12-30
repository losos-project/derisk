use std::sync::atomic::{AtomicUsize, Ordering};

use derisk_machines::Error;

use super::*;

/// What a session hears of `order` where polkit would ask for a
/// password. The keeper's stand-in refuses, which shows it was asked.
fn heard_of(order: Order) -> Option<Heard> {
    let refuse = || Err(Error::Hypervisor("reached".into()));
    order.carry_out(&mut Manager::with(refuse, || false))
}

#[test]
fn nothing_the_desktop_does_by_itself_opens_a_connection_polkit_asks_about() {
    for order in [Order::Apps, Order::Tidy, Order::Screen] {
        let mut manager = Manager::with(|| panic!("opened a connection"), || false);
        assert_eq!(order("sys-net".into()).carry_out(&mut manager), None);
    }
}

#[test]
fn what_a_person_asked_for_reaches_the_keeper_and_says_so_when_it_fails() {
    let why = "reached".to_owned();
    let open = Order::Open {
        machine: "work".into(),
        app: "foot".into(),
    };
    let failed = Heard::Failed {
        machine: "work".into(),
        app: "foot".into(),
        why: why.clone(),
    };
    assert_eq!(heard_of(open), Some(failed));
    let refused = |summary: &str| {
        Some(Heard::Refused(Failure {
            summary: summary.into(),
            why: why.clone(),
        }))
    };
    assert_eq!(
        heard_of(Order::Start("work".into())),
        refused("work could not start")
    );
    assert_eq!(
        heard_of(Order::Show("work".into())),
        refused("work's screen could not be shown")
    );
    assert_eq!(
        heard_of(Order::ShutDown("work".into())),
        refused("work could not be shut down")
    );
}

#[test]
fn an_administrator_keeps_what_the_desktop_does_by_itself() {
    // The keeper is asked, and what fails without a person fails in silence.
    static ASKED: AtomicUsize = AtomicUsize::new(0);
    let refuse = || {
        ASKED.fetch_add(1, Ordering::Relaxed);
        Err(Error::Hypervisor("reached".into()))
    };
    let mut granted = Manager::with(refuse, || true);
    for order in [Order::Screen, Order::Tidy] {
        assert_eq!(order("web".into()).carry_out(&mut granted), None);
    }
    assert_eq!(ASKED.load(Ordering::Relaxed), 2);
}
