//! The portals that ask the person, asked as the frontend asks them, with a
//! script in place of the dialog.

#[path = "../inhibit/bus.rs"]
mod bus;
mod password;
mod print;
mod stand_in;

use std::{collections::HashMap, time::Duration};

use ashpd::zbus::{OwnedVariant, Proxy, Variant, wire::ObjectPath};
use derisk_dialogs::{Answer, Line as _, Offer, Question};

use stand_in::StandIn;

type Reply = (u32, HashMap<String, OwnedVariant>);
type Options = HashMap<&'static str, Variant<'static>>;

fn handle() -> ObjectPath<'static> {
    ObjectPath::try_from("/org/freedesktop/portal/desktop/request/1_2/a").unwrap()
}

fn text(results: &HashMap<String, OwnedVariant>, name: &str) -> String {
    String::try_from(results[name].try_clone().unwrap()).unwrap()
}

#[tokio::test]
async fn only_the_person_lets_an_app() {
    let yes = Answer::yes(vec![], vec![("keep".into(), "true".into())]);
    let Some(person) = StandIn::who_answers(&yes.line().unwrap()).await else {
        return;
    };
    let access = person.portal("Access").await;
    let keep = ("keep", "Keep it", Vec::<(String, String)>::new(), "false");
    let options = Options::from([
        ("grant_label", "Let it".into()),
        ("icon", "camera-web-symbolic".into()),
        ("choices", vec![keep].into()),
    ]);
    let app = "org.example.App";
    let body = (handle(), app, "", "100% sure?", "Because", "", options);
    // An app that found the portal is not the frontend.
    access
        .call::<_, _, Reply>("AccessDialog", &body)
        .await
        .unwrap_err();
    assert_eq!(person.asked(), None);

    person.is_the_frontend().await;
    let (end, results): Reply = access.call("AccessDialog", &body).await.unwrap();
    assert_eq!(end, 0);
    let chosen = results["choices"].try_clone().unwrap();
    let chosen = Vec::<(String, String)>::try_from(chosen).unwrap();
    assert_eq!(chosen, [("keep".to_owned(), "true".to_owned())]);
    let question = Question::read(&person.asked().unwrap()).unwrap();
    assert_eq!(question.title(), "100% sure?");
    assert_eq!(question.app(), app);
    assert_eq!((question.grant(), question.deny()), (Some("Let it"), None));
    assert_eq!(question.icon_name(), Some("camera-web-symbolic"));
    assert_eq!(question.asked()[0].label, "Keep it");
}

#[tokio::test]
async fn a_closed_question_is_not_a_no() {
    for (said, expected) in [(Answer::no().line().unwrap(), 1), (String::new(), 2)] {
        let Some(person) = StandIn::who_answers(&said).await else {
            return;
        };
        person.is_the_frontend().await;
        let access = person.portal("Access").await;
        let body = (handle(), "", "", "Sure?", "", "", Options::new());
        let (end, _): Reply = access.call("AccessDialog", &body).await.unwrap();
        assert_eq!(end, expected);
    }
}

#[tokio::test]
async fn an_app_takes_its_question_back() {
    let Some(person) = StandIn::who_waits().await else {
        return;
    };
    person.is_the_frontend().await;
    let access = person.portal("Access").await;
    let body = (handle(), "", "", "Sure?", "", "", Options::new());
    let close = async {
        while person.asked().is_none() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let name = "org.freedesktop.impl.portal.Request";
        let request: Proxy<'_> = person.object(handle(), name).await;
        request.call::<_, _, ()>("Close", &()).await.unwrap();
    };
    let (answer, ()) = tokio::join!(access.call("AccessDialog", &body), close);
    let (end, _): Reply = answer.unwrap();
    assert_eq!(end, 2);
}

#[tokio::test]
async fn an_app_is_told_what_the_person_left_there() {
    let fields = vec![("name".into(), "Ada".into()), ("id".into(), "ada".into())];
    let yes = Answer::yes(fields, vec![]);
    let Some(person) = StandIn::who_answers(&yes.line().unwrap()).await else {
        return;
    };
    person.is_the_frontend().await;
    let account = person.portal("Account").await;
    let options = Options::from([
        ("reason", "For your recipes.".into()),
        ("account", "al".into()),
        ("name", "Al".into()),
    ]);
    let body = (handle(), "org.example.Recipes", "", options);
    let (end, results): Reply = account.call("GetUserInformation", &body).await.unwrap();
    assert_eq!(end, 0);
    let told = ["id", "name", "image"].map(|name| text(&results, name));
    assert_eq!(told, ["ada", "Ada", ""]);
    let question = Question::read(&person.asked().unwrap()).unwrap();
    assert_eq!(question.body(), "For your recipes.");
    let values = question.fields().iter().map(derisk_dialogs::Field::value);
    assert_eq!(values.collect::<Vec<_>>(), ["Al", "al"]);
}

#[tokio::test]
async fn an_app_is_added_under_the_name_the_person_gives() {
    let yes = Answer::yes(vec![("name".into(), "Mail".into())], vec![]);
    let Some(person) = StandIn::who_answers(&yes.line().unwrap()).await else {
        return;
    };
    person.is_the_frontend().await;
    let launcher = person.portal("DynamicLauncher").await;
    let kinds: u32 = launcher
        .get_property("SupportedLauncherTypes")
        .await
        .unwrap();
    assert_eq!(kinds, 3);
    let icon = || Variant::new(("bytes", Variant::new(b"<svg/>".to_vec())));
    let options = Options::from([("target", "https://example.org/mail".into())]);
    let body = (handle(), "org.example.Web", "", "Inbox", icon(), options);
    let (end, results): Reply = launcher.call("PrepareInstall", &body).await.unwrap();
    assert_eq!((end, text(&results, "name").as_str()), (0, "Mail"));
    // The frontend reads a variant out of the one every result is in.
    let expected = Variant::Variant(Box::new(icon()));
    assert_eq!(*results["icon"], expected);
    let asked = person.asked().unwrap();
    let (question, picture) = asked.split_once('\n').unwrap();
    let question = Question::read(question).unwrap();
    assert_eq!(question.body(), "https://example.org/mail");
    assert_eq!(question.picture_length(), picture.trim_end().len());
    // Nobody adds apps behind the person's back.
    let body = ("org.gnome.Software", Options::new());
    let answer: u32 = launcher.call("RequestInstallToken", &body).await.unwrap();
    assert_ne!(answer, 0);
}

#[tokio::test]
async fn an_app_opens_with_the_one_that_is_chosen() {
    let chosen = "org.example.Viewer".to_owned();
    let Some(person) = StandIn::who_answers(&chosen.line().unwrap()).await else {
        return;
    };
    person.is_the_frontend().await;
    let chooser = person.portal("AppChooser").await;
    let options = Options::from([("filename", "a.png".into()), ("uri", "file:///a".into())]);
    let body = (handle(), "", "", vec!["org.example.Gone"], options);
    let (end, results): Reply = chooser.call("ChooseApplication", &body).await.unwrap();
    assert_eq!((end, text(&results, "choice")), (0, chosen));
    let offer = Offer::read(&person.asked().unwrap()).unwrap();
    assert_eq!(offer.what(), "a.png");
    assert!(offer.apps().is_empty(), "nobody has that app");
}
