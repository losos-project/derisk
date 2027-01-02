//! When a page asks. The systems' programs are not here, so no order is
//! carried out.

use crate::{Act, Guest, GuestModel, State, Status};

/// As losos-desktop's `ios-app-support` prints it.
fn page(state: &str) -> GuestModel {
    let line = format!(
        r#"{{"state":"{state}","detail":"","question":{{"title":"This PC is not made by Apple","text":"It breaks the licence.","answers":[{{"id":"yes","label":"Set up iOS anyway"}}]}}}}"#
    );
    let mut page = GuestModel::new(Guest::Ios);
    page.status = Status::parse(&line).unwrap();
    page
}

#[test]
fn a_page_asks_once_the_person_wants_the_system() {
    let mut page = page("new");
    assert!(page.question().is_none());
    page.act(Act::SetUp);
    assert!(page.busy.is_none(), "nothing is set up before the answer");
    let question = page.question().unwrap();
    assert_eq!(question.title(), "This PC is not made by Apple");
    assert_eq!(question.answers()[0].label(), "Set up iOS anyway");

    page.answer(None);
    assert!(page.question().is_none() && page.busy.is_none());

    page.act(Act::SetUp);
    let answer = page.question().unwrap().answers()[0].clone();
    page.answer(Some(&answer));
    assert_eq!(page.busy.as_deref(), Some("Setting iOS up"));
    assert!(page.question().is_none());
}

#[test]
fn a_setup_that_waits_is_asked_about_at_once() {
    let mut page = page("setting-up");
    assert!(page.question().is_some());
    assert_eq!(page.status.mark(), Some("Waiting"));
    // It has to be told of a no as well.
    page.answer(None);
    assert!(page.busy.is_some());
}

#[test]
fn an_answer_is_asked_for_again_only_to_change_it() {
    let mut page = page("failed");
    page.status.choice = true;
    page.act(Act::SetUp);
    assert!(page.question().is_none() && page.busy.is_some());
    page.busy = None;
    page.act(Act::Choose);
    assert!(page.question().is_some());
    page.status.state = State::Off;
    page.answer(None);
    assert!(page.question().is_none());
}
