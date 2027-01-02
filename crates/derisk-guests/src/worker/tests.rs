use std::time::Duration;

use super::Asker;
use crate::{Guest, State};

#[test]
fn a_missing_program_is_named() {
    let why = Asker::ran("no-such-program", &[]).unwrap_err();
    assert_eq!(
        why,
        "The program no-such-program is missing, and this needs it."
    );
}

#[test]
fn a_program_that_fails_says_why_itself() {
    let why = Asker::ran("sh", &["-c", "echo sh: no room >&2; exit 1"]);
    assert_eq!(why.unwrap_err(), "no room");
}

#[test]
fn a_system_that_starts_is_soon_asked_again_wherever_the_person_is() {
    let mut asker = Asker::of(Guest::Ubuntu);
    let soon = Duration::from_secs(2);
    assert_eq!(asker.pause(State::Starting), soon);
    assert!(asker.pause(State::Running) > soon);
    asker.shown = true;
    assert_eq!(asker.pause(State::Starting), soon);
}
