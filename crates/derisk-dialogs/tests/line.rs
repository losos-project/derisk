//! A question and its answer, written and read.

use derisk_dialogs::{Answer, App, Field, Line as _, Offer, Question};

#[test]
fn a_question_is_one_line() {
    let question = Question::new("Add this to your apps?")
        .from_app("org.example.Browser", "wayland:abc")
        .because("It is a page.\nOf two lines.", "https://example.org")
        .buttons("Add", "")
        .picture(3)
        .field(Field::new("name", "Name", "Example").needed());
    let line = question.line().unwrap();
    assert!(!line.contains('\n'));
    assert_eq!(Question::read(&line).unwrap(), question);
    assert_eq!((question.grant(), question.deny()), (Some("Add"), None));
    let [name] = question.fields() else {
        panic!("one field");
    };
    assert!(name.takes("Mail") && !name.takes("  "));
}

#[test]
fn an_answer_is_one_line() {
    let fields = vec![("name".to_owned(), "Mail".to_owned())];
    let yes = Answer::yes(fields, vec![]);
    assert_eq!(Answer::read(&yes.line().unwrap()).unwrap(), yes);
    assert_eq!((yes.field("name"), yes.field("other")), ("Mail", ""));
    assert!(
        !Answer::read(&Answer::no().line().unwrap())
            .unwrap()
            .is_yes()
    );
}

#[test]
fn an_offer_gets_other_apps() {
    let offer = Offer::new("a.png", "", [App::new("a", "A", "")]);
    let other = offer.clone().with([App::new("b", "B", "")]);
    assert_eq!((other.what(), other.apps()[0].id()), ("a.png", "b"));
    assert_eq!(Offer::read(&offer.line().unwrap()).unwrap(), offer);
}
