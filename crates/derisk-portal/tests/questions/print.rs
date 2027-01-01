//! Documents that apps print.

use std::{fs::File, io::Write as _, os::fd::OwnedFd};

use ashpd::zbus::wire::Fd;
use derisk_dialogs::{Line as _, Pages, Printing, Printout};
use derisk_file_choice::Answer;

use crate::{Options, Reply, StandIn, handle, text};

/// A document of `words`, as an app sends one.
fn document(words: &str) -> Fd<'static> {
    let (read, mut write) = std::io::pipe().unwrap();
    write.write_all(words.as_bytes()).unwrap();
    Fd::from(OwnedFd::from(read))
}

#[tokio::test]
async fn a_document_goes_where_the_person_says() {
    let file = std::env::temp_dir().join(format!("derisk-print-{}.pdf", std::process::id()));
    let picked = Answer {
        uris: vec![format!("file://{}", file.display())],
        ..Answer::default()
    };
    let paper = vec![("PageSize".to_owned(), "A4".to_owned())];
    let printout = Printout::to(None)
        .of(1, Pages::Some(vec![(2, 3)]))
        .with(true, paper);
    let (printout, picked) = (printout.line().unwrap(), picked.line().unwrap());
    let Some(person) = StandIn::who_prints(&printout, &picked).await else {
        return;
    };
    person.is_the_frontend().await;
    let print = person.portal("Print").await;

    let app = "org.example.Editor";
    let settings = Options::from([
        ("n-copies", "3".into()),
        ("printer", "Den".into()),
        ("reverse", "true".into()),
    ]);
    let setup = Options::from([("Orientation", "portrait".into())]);
    let options = Options::from([("has_current_page", true.into())]);
    let body = (handle(), app, "", "My letter", settings, setup, options);
    let (end, results): Reply = print.call("PreparePrint", &body).await.unwrap();
    assert_eq!(end, 0);
    let asked = std::fs::read_to_string(person.path("dialog.print")).unwrap();
    let asked = Printing::read(&asked).unwrap();
    assert_eq!((asked.title(), asked.copies()), ("My letter", 3));
    assert_eq!((asked.queue(), asked.sideways()), ("Den", Some(false)));
    assert!(asked.has_current() && !asked.has_selected());
    let told = |name: &str| {
        let value = results[name].try_clone().unwrap();
        std::collections::HashMap::<String, ashpd::zbus::OwnedVariant>::try_from(value).unwrap()
    };
    let settings = told("settings");
    let words = ["n-copies", "print-pages", "page-ranges", "orientation"];
    let words = words.map(|name| text(&settings, name));
    assert_eq!(words, ["1", "ranges", "1-2", "landscape"]);
    // GTK takes a name it does not know for an A4.
    assert_eq!(text(&settings, "paper-format"), "custom_a4_210x297mm");
    // CUPS turns the order round, so the app is not to.
    assert!(!settings.contains_key("reverse"));
    let setup = told("page-setup");
    assert_eq!(text(&setup, "PPDName"), "A4");
    assert_eq!(
        f64::try_from(setup["Width"].try_clone().unwrap()).unwrap(),
        210.0
    );

    // The yes is for this app, and for one document.
    let token = u32::try_from(results["token"].try_clone().unwrap()).unwrap();
    let options = || Options::from([("token", token.into())]);
    std::fs::remove_file(person.path("dialog.print")).unwrap();
    let body = (handle(), app, "", "My letter", document("%PDF"), options());
    let (end, _): Reply = print.call("Print", &body).await.unwrap();
    assert_eq!(end, 0);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "%PDF");
    assert!(!person.path("dialog.print").exists(), "asked twice");
    let body = (handle(), app, "", "My letter", document("%PDF"), options());
    print.call::<_, _, Reply>("Print", &body).await.unwrap();
    assert!(person.path("dialog.print").exists(), "never asked");
    std::fs::remove_file(file).unwrap();
}

#[tokio::test]
async fn nothing_is_printed_without_a_yes() {
    let Some(person) = StandIn::who_prints("", "").await else {
        return;
    };
    person.is_the_frontend().await;
    let print = person.portal("Print").await;
    let file = Fd::from(OwnedFd::from(File::open("/dev/null").unwrap()));
    let options = Options::from([("token", 1_u32.into())]);
    let body = (handle(), "", "", "", file, options);
    let (end, _): Reply = print.call("Print", &body).await.unwrap();
    assert_eq!(end, 1);
}
