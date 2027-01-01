//! What the Network page says of schizo mode, from what LosOS says.

use derisk_system_settings::schizo::{
    Part, Status, Tor,
    exit::{Exit, Leaves},
    set_argv,
    steps::State::{self, Done, Failed, HeldUp, Running, Waiting},
};

/// `losos-schizo status` of a mode that is on, with `more` lines.
struct On;

impl On {
    fn with(more: &str) -> Status {
        let said = format!("mode=on\nkill-switch=on\nroute=on\nemulated=no\n{more}");
        Status::read(&said).unwrap()
    }

    /// The states of the steps, and what is said at them.
    fn steps(status: &Status, exit: &Exit, late: bool) -> (Vec<State>, String) {
        let steps = status.steps(exit, late);
        let said = steps.iter().filter_map(|step| step.detail.clone());
        let said = said.collect::<Vec<_>>().join(" ");
        (steps.iter().map(|step| step.state).collect(), said)
    }
}

#[test]
fn reads_the_status() {
    let status = On::with(
        "gateway=running\nbooted=yes\ntor-progress=45\ntor-step=requesting_descriptors\n\
         tor-problem=NOROUTE\ntor=connecting\nkernel=restart\n",
    );
    assert_eq!((status.gateway, status.tor), (Part::On, Tor::Connecting));
    assert_eq!((status.booted, status.progress), (Some(true), Some(45)));
    assert_eq!(status.problem.as_deref(), Some("NOROUTE"));
    assert!(status.restart && !status.emulated);
    let off = Status::read("mode=off\ngateway=shut off\ntor=off\n").unwrap();
    assert_eq!((off.on, off.gateway, off.tor), (false, Part::Off, Tor::Off));
    assert_eq!(Status::read("usage: …"), None);
}

#[test]
fn says_why_nothing_goes_out() {
    let said = |more: &str| On::with(more).describe();
    assert!(said("gateway=shut off\ntor=connecting").contains("nothing can go out"));
    assert!(said("gateway=running\ntor=connecting").contains("Connecting"));
    assert!(said("gateway=running\ntor=connected").contains("through Tor"));
}

#[test]
fn shows_each_step_in_its_turn() {
    let none = Exit::default();
    let starting = On::with("gateway=running\nbooted=no\ntor=connecting");
    let (states, _) = On::steps(&starting, &none, false);
    let wait = Waiting;
    assert_eq!(states, [Done, Done, Running, wait, wait, wait, wait, wait]);

    let loading = On::with("gateway=running\nbooted=yes\ntor-progress=45\ntor=connecting");
    let (states, said) = On::steps(&loading, &none, false);
    assert_eq!(states[2..6], [Done, Done, Running, Waiting]);
    assert_eq!(said, "Tor is at 45%.");

    let named = On::with("gateway=running\nbooted=yes\ntor-progress=100\ntor=connected");
    assert_eq!(On::steps(&named, &none, false).0[6..], [Done, Running]);
    let (states, said) = On::steps(&named, &Leaves::Tor.into(), true);
    assert!(states.iter().all(|state| *state == Done));
    assert_eq!(said, "They leave through Tor.");
}

#[test]
fn says_what_holds_a_step_up() {
    let none = Exit::default();
    for (problem, hint) in [
        ("NOROUTE", "cable"),
        ("TIMEOUT", "may block Tor"),
        ("DONE", "may block Tor"),
        ("CLOCK_SKEW", "clock"),
        ("MISC", "MISC"),
    ] {
        let held = On::with(&format!(
            "gateway=running\nbooted=yes\ntor-progress=5\ntor-problem={problem}\ntor=connecting"
        ));
        let (states, said) = On::steps(&held, &none, false);
        assert_eq!(states[3], HeldUp);
        assert!(said.contains(hint), "{problem}: {said}");
    }
    let slow = On::with("gateway=running\nbooted=no\ntor=connecting");
    let (states, said) = On::steps(&slow, &none, true);
    assert_eq!(states[2], HeldUp);
    assert!(said.contains("longer than it should"));
    let gone = On::with("gateway=shut off\ntor=connecting");
    assert_eq!(On::steps(&gone, &none, false).0[2..4], [Failed, Waiting]);
}

#[test]
fn leaves_out_what_an_older_system_does_not_say() {
    let old = Status::read("mode=on\ngateway=running\ntor=connecting\n").unwrap();
    assert_eq!(On::steps(&old, &Exit::default(), false).0, [Done, Running]);
}

#[test]
fn reads_where_connections_leave() {
    for (said, leaves) in [
        ("leaves=tor\n", Leaves::Tor),
        ("leaves=edge\n", Leaves::Edge),
        ("leaves=nowhere\n", Leaves::Nowhere),
        ("leaves=unknown\n", Leaves::Unknown),
    ] {
        assert_eq!(Leaves::read(said), Some(leaves));
    }
    assert_eq!(Leaves::read("usage: …"), None);
}

#[test]
fn is_set_through_its_unit() {
    for (on, unit) in [
        (true, "losos-schizo@on.service"),
        (false, "losos-schizo@off.service"),
    ] {
        assert_eq!(set_argv(on), ["losos-system", "start", unit]);
    }
}
