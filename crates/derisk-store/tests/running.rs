//! Running the flatpak program and calling it off: `tests/data/flatpak` in
//! its place.

#![cfg(target_os = "linux")]

use std::{
    path::Path,
    time::{Duration, Instant},
};

use derisk_store::flatpak::{Flatpak, Local, Stops};

/// flatpak as the store runs it, but the stand-in.
fn local() -> Local {
    Local::at(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/flatpak"))
}

/// Runs `install <how>`, called off at the first line `off` starts, and
/// returns the lines, the answer and how long it took.
fn install(how: &str, off: &str) -> (Vec<String>, Result<String, String>, Duration) {
    let started = Instant::now();
    let stops = Stops::default();
    let mut lines = Vec::new();
    let answer = local().run(&["install", how], &stops.next(), &mut |line| {
        lines.push(line.to_owned());
        if line.starts_with(off) {
            stops.stop();
        }
    });
    (lines, answer, started.elapsed())
}

const NEVER: &str = "never";

#[test]
fn reads_what_flatpak_prints_as_it_comes() {
    let words = local().run(&["say", "language"], &Stops::default().next(), &mut |_| {});
    assert_eq!(words, Ok("C\n".into()), "untranslated");
    let (lines, answer, _) = install("in vain", NEVER);
    assert_eq!(lines, ["Installing 1/1…"]);
    assert_eq!(answer, Err("no space".into()));
    let (lines, answer, _) = install("the last", NEVER);
    assert_eq!(answer, Ok("one\ntwo".into()));
    assert_eq!(lines, ["one"], "an unfinished line is only in the answer");
}

#[test]
fn flatpak_called_off_ends_at_once() {
    let (lines, answer, took) = install("slowly", "Installing 1/2… 9%");
    assert_eq!(lines, ["Installing 1/2… 5%", "Installing 1/2… 9%"]);
    assert_eq!(answer, Err("Cancelled".into()));
    assert!(took < Duration::from_secs(3), "{took:?}");
}

#[test]
fn flatpak_that_does_not_end_when_asked_is_killed() {
    let (_, answer, took) = install("stubbornly", "Installing");
    assert_eq!(answer, Err("Cancelled".into()));
    assert!(took >= Duration::from_secs(5), "it is given time: {took:?}");
    assert!(took < Duration::from_secs(9), "{took:?}");
}

#[test]
fn what_flatpak_leaves_running_is_not_waited_for() {
    let (lines, answer, took) = install("and leave something", NEVER);
    assert!(answer.is_ok() && took < Duration::from_secs(9), "{took:?}");
    // It is this test's to end, as the store never signals but its child.
    let left = std::process::Command::new("/bin/sh")
        .args(["-c", "kill $0", &lines[0]])
        .status();
    assert!(left.unwrap().success());
}

#[test]
fn what_was_called_off_before_it_ran_does_not_run() {
    let stops = Stops::default();
    let stop = stops.next();
    stops.stop();
    let mut lines = 0;
    let answer = local().run(&["install", "slowly"], &stop, &mut |_| lines += 1);
    assert_eq!((answer, lines), (Err("Cancelled".into()), 0));
    // What is asked for next is not called off with it, until closing.
    assert!(!stops.next().asked() && !stops.last().asked());
    stops.close();
    assert!(stops.next().asked() && stops.last().asked() && !stops.never().asked());
}
