use std::{fs, path::PathBuf};

use serde_json::json;

use super::{Book, Instance};
use crate::{
    Standing,
    service::found::{Seen, Service},
};

/// A phone's ID, which is as long as KDE Connect wants one.
fn id() -> String {
    "a".repeat(32)
}

fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("derisk-connect-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn instance(family: i64) -> Instance {
    let answer = json!({ "browserServiceData": [{
        "updateFlag": "added", "family": family, "name": "one",
        "type": "_kdeconnect._udp", "domain": "local", "ifindex": 3,
    }]});
    match Seen::read(&answer).next() {
        Some(Seen::Came(instance)) => instance,
        other => panic!("{other:?}"),
    }
}

fn service(id: &str) -> Service {
    let address = json!({ "family": 2, "address": [127, 0, 0, 1] });
    Service::read(&json!({
        "services": [{ "port": 1716, "addresses": [address] }],
        "txt": [format!("id={id}"), "name=My phone", "type=phone"],
    }))
    .unwrap()
}

fn standings(book: &Book) -> Vec<Standing> {
    let phones = book.phones();
    phones
        .iter()
        .map(|phone| phone.standing().clone())
        .collect()
}

#[test]
fn a_phone_is_called_only_once_somebody_wants_it() {
    let folder = folder("wanted");
    let mut book = Book::of(&folder).unwrap();
    assert!(
        book.came(instance(2), &service(&id())).is_none(),
        "it is off"
    );
    book.turn(true).unwrap();
    assert_eq!(book.came(instance(2), &service(&id())), Some(id()));
    assert_eq!(standings(&book), [Standing::Near]);
    assert!(!book.take_up(&id()));

    book.pair(&id());
    assert_eq!(standings(&book), [Standing::Asking(String::new())]);
    assert!(book.take_up(&id()));
    assert!(!book.take_up(&id()), "one caller is enough");
    let errand = book.next(&id()).unwrap();
    assert!(errand.expected().is_none());
    assert_eq!(errand.addresses().len(), 1);

    book.hung_up(&id());
    assert_eq!(standings(&book), [Standing::Refused]);
    assert!(book.next(&id()).is_none());
    book.pair(&id());
    assert!(book.take_up(&id()), "it can be tried again");
    assert!(book.cancel(&id()).is_none());
    assert_eq!(standings(&book), [Standing::Near]);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_phone_is_near_while_one_announcement_is_left() {
    let folder = folder("near");
    let mut book = Book::of(&folder).unwrap();
    book.turn(true).unwrap();
    book.came(instance(2), &service(&id()));
    book.came(instance(10), &service(&id()));
    book.came(instance(10), &service(&id()));
    book.went(&instance(2));
    assert_eq!(book.phones().len(), 1);
    book.went(&instance(10));
    assert_eq!(standings(&book), []);
    assert_eq!(book.came(instance(2), &service("too-short")), None);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_paired_phone_is_kept_until_it_is_forgotten() {
    let folder = folder("kept");
    let phone = json!({ "name": "My phone", "certificate": [1, 2] });
    let known = json!({ "on": true, "phones": { id(): phone } });
    fs::write(folder.join("phones.json"), known.to_string()).unwrap();
    let mut book = Book::of(&folder).unwrap();
    assert_eq!(standings(&book), [Standing::Away]);
    assert!(!book.take_up(&id()), "it is not near");
    book.came(instance(2), &service(&id()));
    assert!(book.take_up(&id()));
    assert!(book.next(&id()).unwrap().expected().is_some());
    book.hung_up(&id());
    assert_eq!(standings(&book), [Standing::Away]);

    assert!(book.turn(false).unwrap().is_empty());
    assert!(!book.take_up(&id()), "it is off");
    assert_eq!(standings(&book), [Standing::Away]);
    book.turn(true).unwrap();
    book.came(instance(2), &service(&id()));

    assert!(book.forget(&id()).unwrap().is_none());
    assert_eq!(standings(&book), [Standing::Near]);
    assert_eq!(standings(&Book::of(&folder).unwrap()), []);
    fs::remove_dir_all(folder).unwrap();
}
