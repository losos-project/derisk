//! What the dialogs show, and what it takes for a yes.

use derisk_dialogs::{Answer, App, Choice, Field, Offer, Question};
use derisk_gpui_dialogs::{Ask, OpenWith, Said};
use derisk_gpui_kit::reading::{Screen, Sealed};
use derisk_gpui_shell::sheet::SheetView;
use gpui::{AppContext as _, Keystroke, Render};

fn asking(question: Question) -> (Screen<SheetView>, Said<Answer>) {
    let said = Said::default();
    let answer = said.clone();
    let screen = Screen::open(468.0, |window, cx| {
        cx.new(|cx| Ask::view(question, answer, window, cx))
    });
    (screen.unwrap(), said)
}

fn offering(offer: Offer) -> (Screen<OpenWith>, Said<String>) {
    let said = Said::default();
    let answer = said.clone();
    let screen = Screen::open(468.0, |window, cx| {
        cx.new(|cx| OpenWith::new(offer, answer, window, cx))
    });
    (screen.unwrap(), said)
}

/// The answer once it is through, which closes the window.
fn answer(screen: &mut Screen<SheetView>, said: &Said<Answer>) -> Option<Answer> {
    let _ = screen.lines();
    said.take()
}

/// Presses `keys` one after the other.
fn keys<V: Render>(screen: &mut Screen<V>, keys: &[&'static str]) {
    for key in keys {
        let key = Keystroke::parse(key).unwrap();
        screen.press_key(key).unwrap();
    }
}

fn camera() -> Question {
    let quality = Choice {
        id: "quality".into(),
        label: "Quality".into(),
        options: vec![
            ("low".into(), "Small".into()),
            ("high".into(), "Large".into()),
        ],
        chosen: "high".into(),
    };
    let sound = Choice {
        id: "sound".into(),
        label: "Microphone as well".into(),
        options: vec![],
        chosen: "false".into(),
    };
    Question::new("Let Cheese use the camera?")
        .because("It wants to take pictures.", "")
        .choices([quality, sound])
}

#[test]
fn enter_is_not_a_yes() {
    Sealed::run("enter_is_not_a_yes", |_| {
        let (mut screen, said) = asking(camera());
        keys(&mut screen, &["enter", "space", "enter"]);
        assert_eq!(answer(&mut screen, &said), None);
        // Nor is one in a text.
        let named = Question::new("Add it?").field(Field::new("name", "Name", "Mail"));
        let (mut screen, said) = asking(named);
        keys(&mut screen, &["tab", "enter", "enter"]);
        assert_eq!(answer(&mut screen, &said), None);
        // Tab reaches the field, No and Yes, in that order.
        keys(&mut screen, &["tab", "tab", "enter"]);
        let answer = answer(&mut screen, &said).unwrap();
        assert!(answer.is_yes());
        assert_eq!(answer.field("name"), "Mail");
    });
}

#[test]
fn a_click_answers_with_the_choices() {
    Sealed::run("a_click_answers_with_the_choices", |_| {
        let (mut screen, said) = asking(camera());
        let twice = screen.words("Permission").unwrap().twice(&[]);
        assert!(twice.is_empty(), "{twice}");
        assert!(screen.press("Microphone as well").unwrap());
        assert!(screen.press("Allow").unwrap());
        let (quality, sound) = (("quality", "high"), ("sound", "true"));
        let expected = [quality, sound].map(|(id, on)| (id.to_owned(), on.to_owned()));
        assert_eq!(answer(&mut screen, &said).unwrap().choices(), expected);

        let (mut screen, said) = asking(camera().buttons("Use it", "Not now"));
        assert!(screen.press("Not now").unwrap());
        assert_eq!(answer(&mut screen, &said), Some(Answer::no()));

        let (mut screen, said) = asking(camera());
        keys(&mut screen, &["escape"]);
        assert_eq!(answer(&mut screen, &said), Some(Answer::no()));
    });
}

#[test]
fn a_yes_waits_for_what_it_needs() {
    Sealed::run("a_yes_waits_for_what_it_needs", |_| {
        let name = Field::new("name", "Name", "").needed();
        let (mut screen, said) = asking(Question::new("Add it?").field(name));
        assert!(screen.press("Allow").unwrap());
        assert_eq!(answer(&mut screen, &said), None);
        keys(&mut screen, &["tab"]);
        screen.write("mail").unwrap();
        assert!(screen.press("Allow").unwrap());
        assert_eq!(answer(&mut screen, &said).unwrap().field("name"), "mail");
    });
}

#[test]
fn a_password_is_typed_and_sent_off() {
    Sealed::run("a_password_is_typed_and_sent_off", |_| {
        let password = || Field::new("password", "Password", "").secret();
        let question = Question::new("Unlock it?").warning("That was wrong.");
        let (mut screen, said) = asking(question.field(password()));
        screen.write(" hunter2 ").unwrap();
        let lines = screen.lines().unwrap();
        assert!(lines.iter().any(|line| line == "That was wrong."));
        assert!(!lines.iter().any(|line| line.contains("hunter2")));
        keys(&mut screen, &["enter"]);
        // A space belongs to it.
        assert_eq!(
            answer(&mut screen, &said).unwrap().field("password"),
            " hunter2 "
        );

        let again = Field::new("again", "Once more", "").secret();
        let question = Question::new("Choose one");
        let question = question
            .field(password())
            .field(again.repeating("password"));
        let (mut screen, said) = asking(question);
        screen.write("a").unwrap();
        keys(&mut screen, &["enter", "tab", "enter"]);
        assert_eq!(answer(&mut screen, &said), None);
        screen.write("a").unwrap();
        keys(&mut screen, &["enter"]);
        assert_eq!(answer(&mut screen, &said).unwrap().field("password"), "a");
    });
}

#[test]
fn an_app_is_picked_from_those_that_are_there_now() {
    Sealed::run("an_app_is_picked_from_those_that_are_there_now", |_| {
        let viewer = App::new("org.example.Viewer", "Viewer", "");
        let editor = App::new("org.example.Editor", "Editor", "");
        let (mut screen, said) = offering(Offer::new("a.png", "", [viewer]));
        let lines = screen.lines().unwrap();
        assert_eq!(lines[0], "Open “a.png” with");
        screen
            .update(|this, _, cx| this.replace(&Offer::new("", "", [editor]), cx))
            .unwrap();
        assert!(!screen.press("Viewer").unwrap());
        assert!(screen.press("Editor").unwrap());
        assert_eq!(said.take().as_deref(), Some("org.example.Editor"));

        let (mut screen, said) = offering(Offer::new("a.xyz", "", []));
        assert!(screen.press("Close").unwrap());
        assert_eq!(said.take(), None);
    });
}
