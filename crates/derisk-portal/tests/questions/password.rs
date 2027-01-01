//! Passwords, asked for as gcr does it for gnome-keyring and GPG.

use std::{collections::HashMap, time::Duration};

use ashpd::zbus::{OwnedVariant, Proxy, Variant, interface, wire::ObjectPath};
use derisk_dialogs::{Answer, Line as _, Question};
use derisk_secret_exchange::Exchange;
use tokio::sync::mpsc;

use crate::{Options, StandIn};

/// What the keyring hears: the reply, what changed, and its side of the key.
type Heard = (String, HashMap<String, OwnedVariant>, String);

struct Callback(mpsc::UnboundedSender<Option<Heard>>);

#[interface(
    name = "org.gnome.keyring.internal.Prompter.Callback",
    crate = "ashpd::zbus"
)]
impl Callback {
    fn prompt_ready(
        &self,
        reply: String,
        properties: HashMap<String, OwnedVariant>,
        exchange: String,
    ) {
        self.0.send(Some((reply, properties, exchange))).unwrap();
    }

    fn prompt_done(&self) {
        self.0.send(None).unwrap();
    }
}

/// A program that asks at `path`, and what it hears.
async fn caller(
    person: &StandIn,
    path: &str,
) -> (ObjectPath<'static>, mpsc::UnboundedReceiver<Option<Heard>>) {
    let (send, heard) = mpsc::unbounded_channel();
    let path = ObjectPath::try_from(path.to_owned()).unwrap();
    let server = person.frontend().object_server();
    server.at(&path, Callback(send)).await.unwrap();
    (path, heard)
}

async fn prompter(person: &StandIn) -> Proxy<'static> {
    let path = ObjectPath::try_from("/org/gnome/keyring/Prompter").unwrap();
    person
        .object(path, "org.gnome.keyring.internal.Prompter")
        .await
}

#[tokio::test]
async fn the_keyring_gets_the_password() {
    let typed = vec![("password".to_owned(), "hunter2".to_owned())];
    let yes = Answer::yes(typed, vec![("choice".into(), "true".into())]);
    let Some(person) = StandIn::who_answers(&yes.line().unwrap()).await else {
        return;
    };
    let prompter = prompter(&person).await;
    let (path, mut heard) = caller(&person, "/a").await;
    let (other, mut waiting) = caller(&person, "/b").await;
    let none: () = prompter.call("BeginPrompting", &(&path,)).await.unwrap();
    let () = none;
    let (reply, _, hello) = heard.recv().await.unwrap().unwrap();
    assert_eq!(reply, "");
    prompter
        .call::<_, _, ()>("BeginPrompting", &(&other,))
        .await
        .unwrap();
    // One at a time.
    let options = || Options::new();
    let early = ("password", options(), hello.as_str());
    let early = (&other, early.0, early.1, early.2);
    prompter
        .call::<_, _, ()>("PerformPrompt", &early)
        .await
        .unwrap_err();

    let mut mine = Exchange::new().unwrap();
    mine.hear(&hello).unwrap();
    let asked = Options::from([
        ("title", "Unlock Login Keyring".into()),
        ("message", "Authentication required".into()),
        ("choice-label", "Unlock it from now _on".into()),
        ("continue-label", "_Unlock".into()),
        ("password-new", true.into()),
    ]);
    let body = (&path, "password", asked, mine.hello());
    prompter
        .call::<_, _, ()>("PerformPrompt", &body)
        .await
        .unwrap();
    let (reply, changed, sent) = heard.recv().await.unwrap().unwrap();
    assert_eq!(reply, "yes");
    let chosen = Variant::Variant(Box::new(true.into()));
    assert_eq!(*changed["choice-chosen"], chosen);
    let strength = Variant::Variant(Box::new(1_i32.into()));
    assert_eq!(*changed["password-strength"], strength);
    // `derisk-secret-exchange` tests what is in it.
    assert!(sent.contains("\nsecret=") && !sent.contains("hunter2"));
    let question = Question::read(&person.asked().unwrap()).unwrap();
    assert_eq!(question.name(), Some("Unlock Login Keyring"));
    assert_eq!(question.title(), "Authentication required");
    assert_eq!(question.grant(), Some("Unlock"));
    assert_eq!(question.asked()[0].label, "Unlock it from now on");
    let [password, again] = question.fields() else {
        panic!("a new one is typed twice");
    };
    assert!(password.is_secret() && again.is_secret());
    assert_eq!(again.repeats(), Some(password.id()));

    // What it does not say again stays, and a yes has no password in it.
    let body = (&path, "confirm", options(), "");
    prompter
        .call::<_, _, ()>("PerformPrompt", &body)
        .await
        .unwrap();
    let (reply, _, sent) = heard.recv().await.unwrap().unwrap();
    assert!(reply == "yes" && !sent.contains("secret"));

    prompter
        .call::<_, _, ()>("StopPrompting", &(&path,))
        .await
        .unwrap();
    assert!(heard.recv().await.unwrap().is_none());
    assert!(waiting.recv().await.unwrap().is_some(), "its turn now");
}

#[tokio::test]
async fn a_program_that_stops_gets_nothing() {
    let Some(person) = StandIn::who_waits().await else {
        return;
    };
    let prompter = prompter(&person).await;
    let (path, mut heard) = caller(&person, "/a").await;
    prompter
        .call::<_, _, ()>("BeginPrompting", &(&path,))
        .await
        .unwrap();
    let (_, _, hello) = heard.recv().await.unwrap().unwrap();
    let body = (&path, "password", Options::new(), hello);
    prompter
        .call::<_, _, ()>("PerformPrompt", &body)
        .await
        .unwrap();
    while person.asked().is_none() {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    prompter
        .call::<_, _, ()>("StopPrompting", &(&path,))
        .await
        .unwrap();
    assert!(heard.recv().await.unwrap().is_none());
    let more = tokio::time::timeout(Duration::from_millis(200), heard.recv());
    assert!(more.await.is_err(), "it was told an answer");
}
