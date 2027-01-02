//! Questions in the session's own dialog, with a socket in place of the
//! session.

use std::time::Duration;

use ashpd::zbus::Proxy;
use derisk_dialogs::{Answer, Line as _, Question};
use derisk_portal::agent::Session;
use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader, Lines},
    net::{
        UnixListener,
        unix::{OwnedReadHalf, OwnedWriteHalf},
    },
    time::timeout,
};

use crate::{Options, Reply, StandIn, handle};

/// The session's end of the socket.
pub struct Desk(UnixListener);

/// One program's connection to it.
pub struct Caller {
    lines: Lines<BufReader<OwnedReadHalf>>,
    write: OwnedWriteHalf,
}

impl Desk {
    pub fn open(name: &str) -> (Self, Session) {
        let name = format!("derisk-{name}-{}.sock", std::process::id());
        let socket = std::env::temp_dir().join(name);
        let _ = std::fs::remove_file(&socket);
        let desk = UnixListener::bind(&socket).unwrap();
        (Self(desk), Session::at(socket))
    }

    /// The next one to ask, and its question.
    async fn asked(&self) -> (Caller, Question) {
        let (caller, mut request) = self.called().await;
        assert_eq!(request["method"], "question");
        let question = serde_json::from_value(request["question"].take());
        (caller, question.unwrap())
    }

    /// The next one to call, and its request.
    pub async fn called(&self) -> (Caller, Value) {
        let (read, write) = self.0.accept().await.unwrap().0.into_split();
        let mut lines = BufReader::new(read).lines();
        let line = lines.next_line().await.unwrap().unwrap();
        (
            Caller { lines, write },
            serde_json::from_str(&line).unwrap(),
        )
    }
}

impl Caller {
    /// Sends it `line`.
    pub async fn hears(&mut self, line: &Value) {
        let line = format!("{line}\n");
        self.write.write_all(line.as_bytes()).await.unwrap();
    }
}

#[tokio::test]
async fn the_session_asks_and_no_window_does() {
    let (desk, session) = Desk::open("asks");
    let no = Answer::no().line().unwrap();
    let Some(person) = StandIn::with_session(&no, Some(session)).await else {
        return;
    };
    person.is_the_frontend().await;
    let access = person.portal("Access").await;
    let body = (handle(), "", "", "Sure?", "", "", Options::new());
    let yes = async {
        let (mut caller, question) = desk.asked().await;
        assert_eq!(question.title(), "Sure?");
        caller.hears(&json!({"ok": true, "result": null})).await;
        let answer = Answer::yes(vec![], vec![]);
        let event = json!({"event": "answer", "answer": answer});
        caller.hears(&event).await;
    };
    let (reply, ()) = tokio::join!(access.call("AccessDialog", &body), yes);
    let (end, _): Reply = reply.unwrap();
    assert_eq!(end, 0);
    assert_eq!(person.asked(), None);
}

#[tokio::test]
async fn the_session_hears_that_an_app_gave_up() {
    let (desk, session) = Desk::open("gave-up");
    let Some(person) = StandIn::with_session("", Some(session)).await else {
        return;
    };
    person.is_the_frontend().await;
    let access = person.portal("Access").await;
    let body = (handle(), "", "", "Sure?", "", "", Options::new());
    let close = async {
        let (mut caller, _) = desk.asked().await;
        caller.hears(&json!({"ok": true, "result": null})).await;
        let name = "org.freedesktop.impl.portal.Request";
        let request: Proxy<'_> = person.object(handle(), name).await;
        request.call::<_, _, ()>("Close", &()).await.unwrap();
        let end = timeout(Duration::from_secs(5), caller.lines.next_line());
        assert_eq!(end.await.unwrap().unwrap(), None);
    };
    let (reply, ()) = tokio::join!(access.call("AccessDialog", &body), close);
    let (end, _): Reply = reply.unwrap();
    assert_eq!(end, 2);
}

#[tokio::test]
async fn a_window_asks_where_the_session_does_not() {
    let (desk, session) = Desk::open("refuses");
    let yes = Answer::yes(vec![], vec![]).line().unwrap();
    let Some(person) = StandIn::with_session(&yes, Some(session)).await else {
        return;
    };
    person.is_the_frontend().await;
    let access = person.portal("Access").await;
    let body = (handle(), "", "", "Sure?", "", "", Options::new());
    let refuse = async {
        let (mut caller, _) = desk.asked().await;
        caller.hears(&json!({"ok": false, "error": "no"})).await;
    };
    let (reply, ()) = tokio::join!(access.call("AccessDialog", &body), refuse);
    let (end, _): Reply = reply.unwrap();
    assert_eq!(end, 0);
    assert!(person.asked().is_some());
}
