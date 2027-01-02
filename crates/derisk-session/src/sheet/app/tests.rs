//! Who asks, who answers, and who gets to hear it.

use std::sync::mpsc;

use derisk_dialogs::{Answer, Field, Question};
use derisk_gpui_shell::sheet::Reply;
use serde_json::{Value, json};

use crate::{Options, Session};

fn desk() -> Session {
    Session::new(&Options {
        size: (1920, 1080),
        ..Options::default()
    })
}

/// A session, and the program that asks it something.
struct Asker {
    conn: u64,
    replies: (mpsc::Sender<String>, mpsc::Receiver<String>),
    events: (mpsc::Sender<String>, mpsc::Receiver<String>),
}

impl Asker {
    fn new(conn: u64) -> Self {
        Self {
            conn,
            replies: mpsc::channel(),
            events: mpsc::channel(),
        }
    }

    /// Whether `session` takes the question.
    fn asks(&self, session: &mut Session, question: &Question) -> bool {
        let line = json!({"method": "question", "question": question}).to_string();
        session.agent_line(self.conn, &line, self.replies.0.clone(), &self.events.0);
        let reply: Value = serde_json::from_str(&self.replies.1.recv().unwrap()).unwrap();
        reply["ok"] == json!(true)
    }

    fn hears(&self) -> Option<Answer> {
        let mut event: Value = serde_json::from_str(&self.events.1.try_recv().ok()?).unwrap();
        assert_eq!(event["event"], "answer");
        Some(serde_json::from_value(event["answer"].take()).unwrap())
    }
}

/// The title of the dialog that `session` shows now.
fn title(session: &mut Session) -> Option<String> {
    let question = session.question();
    session.sheet.shown = question;
    let shown = session.sheet.shown.as_ref();
    shown.map(|shown| shown.sheet.title.clone())
}

#[test]
fn programs_ask_one_after_the_other() {
    let mut session = desk();
    let (camera, folder) = (Asker::new(1), Asker::new(2));
    assert!(camera.asks(&mut session, &Question::new("The camera?")));
    assert!(!camera.asks(&mut session, &Question::new("And more?")));
    assert!(folder.asks(&mut session, &Question::new("A folder?")));
    assert!(session.dialog_open());

    assert_eq!(title(&mut session).as_deref(), Some("The camera?"));
    let yes = Answer::yes(vec![], vec![("sound".into(), "true".into())]);
    // What was done to another dialog is no answer to this one.
    session.sheet_reply((7, Reply::Answer(yes.clone())));
    assert_eq!(camera.hears(), None);
    session.sheet_reply((0, Reply::Answer(yes.clone())));
    assert_eq!((camera.hears(), folder.hears()), (Some(yes), None));

    assert_eq!(title(&mut session).as_deref(), Some("A folder?"));
    session.asker_gone(2);
    assert_eq!(title(&mut session), None);
    assert!(!session.dialog_open());
}

#[test]
fn a_password_is_known_to_be_one() {
    let mut session = desk();
    let field = Field::new("password", "Password", "").secret();
    let keyring = Asker::new(1);
    assert!(keyring.asks(&mut session, &Question::new("Unlock it?").field(field)));
    assert!(session.is_asked_secret());
    session.asker_gone(1);
    assert!(!session.is_asked_secret());
}
