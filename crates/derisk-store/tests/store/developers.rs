//! Who makes an app, asked for when their name is clicked.

use std::collections::HashMap;

use derisk_store::{App, Developer, Page, StoreModel};

use super::net::Net;

fn app(store: &StoreModel) -> App {
    store.apps().get(Net::app()).unwrap().clone()
}

fn failure(store: &StoreModel) -> &str {
    match store.developer(Net::app()) {
        Some(Developer::Failed(why)) => why,
        other => panic!("did not fail: {other:?}"),
    }
}

#[test]
fn nobody_is_asked_before_the_name_is_clicked() {
    let net = Net::painter();
    let mut store = net.loaded();
    assert!(store.leads_to_developer(&app(&store)));
    store.go(Page::App(Net::app().into()));
    store.receive();
    assert_eq!(net.through(), []);
}

#[test]
fn the_account_that_proved_an_app_is_shown() {
    let net = Net::painter();
    let store = net.store();
    let Some(Developer::Ready(profile)) = store.developer(Net::app()) else {
        panic!("not found: {:?}", store.developer(Net::app()));
    };
    assert_eq!(profile.about(), "I paint");
    assert_eq!(profile.accounts()[0].name(), "painter");
    assert_eq!(net.through(), [None]);
}

#[test]
fn a_name_that_leads_nowhere_is_no_link_any_more() {
    let store = Net::default().store();
    let found = store.developer(Net::app());
    assert!(matches!(found, Some(Developer::Nobody)));
    assert!(!store.leads_to_developer(&app(&store)));
}

#[test]
fn with_tor_chosen_it_is_tor_or_nothing() {
    let proxy = "socks5h://127.0.0.1:9";
    let tor = Net::painter()
        .saying("route", Ok("tor\n"))
        .saying("proxy", Ok("socks5h://127.0.0.1:9\n"));
    let store = tor.store();
    let found = store.developer(Net::app());
    assert!(matches!(found, Some(Developer::Ready(_))));
    assert_eq!(tor.through(), [Some(proxy.to_owned())]);

    let broken = [("proxy", Err(2)), ("route", Ok("?")), ("route", Err(1))];
    for (command, says) in broken {
        let net = Net::painter().saying("route", Ok("tor\n"));
        let net = net.saying(command, says);
        assert_ne!(failure(&net.store()), "");
        assert_eq!(net.through(), [], "{command} {says:?}");
    }
}

#[test]
fn a_failure_is_forgotten_with_the_page() {
    let mut store = Net::painter().saying("route", Err(1)).store();
    assert_eq!(failure(&store), "no such command");
    store.back();
    assert!(store.developer(Net::app()).is_none());
    Net::open(&mut store);
    assert_eq!(failure(&store), "no such command");
}

#[test]
fn their_pictures_come_with_the_icons_and_small() {
    let face = "https://avatars.example.org/1";
    let (gone, inner) = ("https://avatars.example.org/2", "http://localhost/");
    let net = Net::painter().with(face, "a picture");
    let mut store = net.store();
    for address in [face, face, gone, inner] {
        store.ask_picture(address);
    }
    let mut pictures = HashMap::new();
    while store.waiting() {
        pictures.extend(store.receive().1);
    }
    let size = pictures[face].as_ref().map(image::RgbaImage::dimensions);
    assert_eq!(size, Some((640, 160)));
    assert!(pictures[gone].is_none() && pictures[inner].is_none());
    let asked = net.asked();
    assert_eq!(asked.iter().filter(|asked| *asked == face).count(), 1);
    assert!(!asked.iter().any(|asked| asked.contains("localhost")));
}
