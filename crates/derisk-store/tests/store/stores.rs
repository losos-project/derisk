//! The apps of other systems: their lists, asking their stores, and what
//! an order for one runs.

use std::sync::Arc;

use derisk_store::{Answer, Next, Page, Platform, Source, Trial};

use super::{fake::Fake, los::Los};

#[test]
fn a_systems_apps_come_from_the_lists() {
    let (los, store) = Los::default().store();
    let shelves = store.stores.shelves.clone().unwrap();
    let names = |platform| -> Vec<String> {
        let entries = shelves.of(platform, None);
        entries.map(|e| e.first().component.name.clone()).collect()
    };
    assert_eq!(names(Platform::Android), ["Duel", "Vault"]);
    assert_eq!(names(Platform::Windows), [""; 0]);
    assert_eq!(shelves.categories(Platform::Android)[0].1, 1);
    let vault = shelves.get("fdroid/org.example.vault").unwrap();
    assert_eq!(vault.picture(), Some(("fdroid/org.example.vault", 0)));
    assert_eq!(vault.source(), Some(Source::FDroid));
    let empty = Trial::Problem("shows an empty window".into());
    assert_eq!(shelves.trial(vault), Some(empty));
    let duel = shelves.get("fdroid/org.example.duel").unwrap();
    assert_eq!(shelves.trial(duel), Some(Trial::NotTested));
    assert_eq!(store.tor(), Some(false));
    assert_eq!(los.times("losos-catalogues search"), 0);
}

#[test]
fn a_computer_without_the_program_has_flathub_alone() {
    let (_, store) = Arc::new(Fake::default()).loaded();
    assert!(store.stores.shelves.is_none() && store.tor().is_none());
    assert_eq!(store.askable().count(), 0);
}

#[test]
fn a_search_asks_only_the_stores_that_were_chosen() {
    let (los, mut store) = Los::default().store();
    store.query = "Vault".into();
    assert_eq!(store.found(), ["fdroid/org.example.vault"]);
    store.ask_too(Source::Play, true);
    Fake::until(&mut store, "Google Play's answer", |s| {
        s.answer(Source::Play) == Answer::Here && !s.waiting()
    });
    // An app that both have is shown once, and Google Play's own way of
    // finding "Your money" is kept.
    let found = ["fdroid/org.example.vault", "play/com.example.bank"];
    assert_eq!(store.found(), found);
    assert_eq!(los.times("losos-catalogues search"), 1);
    assert!(los.has_run("losos-catalogues search play Vault"));
    let choices = store.choices("play/org.example.vault");
    let sources: Vec<Source> = choices.iter().map(|(source, _)| *source).collect();
    assert_eq!(sources, [Source::FDroid, Source::Play]);
    store.go(Page::App("play/org.example.vault".into()));
    assert_eq!(store.name("play/org.example.vault"), "Vault for you");
}

#[test]
fn a_page_of_a_system_without_a_list_searches_its_store() {
    let (los, mut store) = Los::default().store();
    store.go(Page::Platform(Platform::Iphone, None));
    store.query = "Vault".into();
    Fake::until(&mut store, "the App Store's answer", |s| {
        los.times("losos-catalogues search") == 1 && !s.waiting()
    });
    assert_eq!(store.found(), ["iphone-app-store/42"]);
    let apps = store.apps();
    let app = apps.get("iphone-app-store/42").unwrap();
    let problem = Trial::Problem("Encrypted.".into());
    assert_eq!(apps.trial(app), Some(problem));
    store.install("iphone-app-store/42");
    Fake::settle(&mut store);
    assert!(los.has_run("losos-catalogues page iphone-app-store 42"));
}

#[test]
fn a_store_that_refuses_says_so() {
    let run = "losos-catalogues search play vault";
    let why = "Google Play refused the connection through Tor (HTTP 403)";
    let (_, mut store) = Los::failing([(run, (1, why))]).store();
    store.query = "vault".into();
    store.ask_too(Source::Play, true);
    Fake::until(&mut store, "the refusal", |s| {
        s.answer(Source::Play) == Answer::Failed(why)
    });
    assert_eq!(store.found(), ["fdroid/org.example.vault"]);
}

#[test]
fn installing_runs_the_program_and_offers_what_is_next() {
    let fails = [
        (
            "losos-catalogues install fdroid org.example.vault",
            (3, "Android is not set up"),
        ),
        (
            "losos-catalogues install play com.example.bank",
            (4, "Not free"),
        ),
    ];
    let (los, mut store) = Los::failing(fails).store();
    store.install("fdroid/org.example.vault");
    Fake::settle(&mut store);
    assert_eq!(store.status, Some(Err("Android is not set up".into())));
    assert_eq!(store.next, Some(Next::SetUp(Platform::Android)));
    store.go_on();
    Fake::settle(&mut store);
    assert!(los.has_run("derisk launch org.derisk.compatibility --action android"));
    assert_eq!((&store.next, &store.status), (&None, &None));

    store.query = "bank".into();
    store.ask_too(Source::Play, true);
    let bank = "play/com.example.bank";
    Fake::until(&mut store, "the bank", |s| s.apps().get(bank).is_some());
    store.install(bank);
    Fake::settle(&mut store);
    let id = "com.example.bank".to_owned();
    assert_eq!(store.next, Some(Next::OwnStore(Source::Play, id)));
    store.go_on();
    Fake::settle(&mut store);
    assert!(los.has_run("losos-catalogues page play com.example.bank"));
}

#[test]
fn an_app_on_the_phone_opens_there_and_tor_is_a_switch() {
    let (los, mut store) = Los::default().store();
    let duel = "fdroid/org.example.duel";
    assert!(!store.on_phone("fdroid/org.example.vault"));
    store.set_tor(true);
    Fake::settle(&mut store);
    assert!(los.has_run("losos-system start losos-store-tor@on.service"));
    assert_eq!(los.times("losos-catalogues route"), 2);
    assert!(store.on_phone(duel));
    store.open(duel);
    Fake::settle(&mut store);
    assert!(los.has_run("android-app-support run org.example.duel"));
}
