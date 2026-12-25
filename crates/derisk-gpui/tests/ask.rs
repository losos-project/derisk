//! The consent dialog's arguments, read and written.

use derisk_gpui::ask::Question;
use mcsapi_ui::dialog::ParentWindow;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn reads_what_it_writes() {
    let question = Question {
        app: "Firefox".into(),
        title: "Take a screenshot?".into(),
        subtitle: "Firefox wants a picture of the whole screen.".into(),
        body: String::new(),
        grant: "Take Screenshot".into(),
        deny: "Cancel".into(),
        parent: ParentWindow::Wayland("abc".into()),
    };
    assert_eq!(Question::from_args(question.to_args()), Ok(question));
}

#[test]
fn needs_a_title_and_values() {
    assert!(Question::from_args(args(&[])).is_err());
    assert!(Question::from_args(args(&["--title"])).is_err());
    assert!(Question::from_args(args(&["--title", "x", "--bogus", "y"])).is_err());
    let question = Question::from_args(args(&["--title", "x"])).unwrap();
    assert_eq!(
        (question.grant.as_str(), question.deny.as_str()),
        ("Allow", "Deny")
    );
}
