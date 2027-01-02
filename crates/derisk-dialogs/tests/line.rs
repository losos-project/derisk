//! A question and its answer, written and read.

use derisk_dialogs::{
    Answer, App, Field, Line as _, Offer, Pages, Picture, Printing, Printout, Question,
};

#[test]
fn a_question_is_one_line() {
    let question = Question::new("Add this to your apps?")
        .from_app("org.example.Browser", "wayland:abc")
        .because("It is a page.\nOf two lines.", "https://example.org")
        .buttons("Add", "")
        .picture(Some(Picture::new(1, 1, vec![255, 0, 0, 255])))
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

#[test]
fn a_printout_is_one_line() {
    let printing = Printing::new("Letter", "").as_before("Office", 0);
    assert_eq!((printing.copies(), printing.sideways()), (1, None));
    assert_eq!(Printing::read(&printing.line().unwrap()).unwrap(), printing);
    let options = vec![("PageSize".to_owned(), "A4".to_owned())];
    let printout = Printout::to(Some("Office".into()))
        .of(2, Pages::Current)
        .with(true, options);
    assert_eq!(Printout::read(&printout.line().unwrap()).unwrap(), printout);
    assert_eq!(printout.option("PageSize"), Some("A4"));
    assert_eq!(printout.option("Duplex"), None);
}

#[test]
fn pages_are_read_as_people_type_them() {
    let pages = Pages::typed(" 1 - 3, 5,").unwrap();
    assert_eq!(pages, Pages::Some(vec![(1, 3), (5, 5)]));
    assert_eq!(pages.numbers(1).as_deref(), Some("1-3,5"));
    assert_eq!(pages.numbers(0).as_deref(), Some("0-2,4"));
    for wrong in ["", ",", "0", "3-1", "a", "1-", "-2", "1-2-3"] {
        assert_eq!(Pages::typed(wrong), None, "{wrong}");
    }
    assert_eq!(Pages::All.numbers(1), None);
}
