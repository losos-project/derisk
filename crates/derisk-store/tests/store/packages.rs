//! Package files of every system, which LosOS's program hands over.

use std::path::Path;

use derisk_store::{Page, StoreModel};

use super::{fake::Fake, los::Los};

const OFFICE: &str = "/home/ann/Downloads/office.iso";

fn known(store: &mut StoreModel, path: &str) {
    store.open_package(Path::new(path));
    Fake::until(store, "what the package is", |s| {
        s.file_at(Path::new(path)).is_some()
    });
}

#[test]
fn a_package_waits_for_the_person_and_then_goes_to_its_system() {
    let (los, mut store) = Los::default().store();
    known(&mut store, OFFICE);
    assert_eq!(store.page, Page::Package(OFFICE.into()));
    let package = store.file_at(Path::new(OFFICE)).unwrap().clone().unwrap();
    assert_eq!(package.verb(), "Open in Windows");
    assert_eq!(los.times("losos-packages install"), 0);
    store.take_package(Path::new(OFFICE));
    Fake::settle(&mut store);
    assert!(los.has_run(&format!("losos-packages install {OFFICE}")));
    let done = "Opened office.iso in Windows".to_owned();
    assert_eq!(store.status, Some(Ok(done)));
}

#[test]
fn a_system_that_is_not_set_up_is_not_waited_for() {
    let (los, mut store) = Los::default().store();
    let path = "/home/ann/tool.deb";
    known(&mut store, path);
    store.take_package(Path::new(path));
    Fake::settle(&mut store);
    assert!(los.has_run(&format!("losos-packages install {path}")));
    let done = "tool.deb is installed once Ubuntu is set up".to_owned();
    assert_eq!(store.status, Some(Ok(done)));
}

#[test]
fn what_nothing_here_opens_says_why() {
    let why = "It is an AppImage. No system here opens it.";
    let run = "losos-packages about /home/ann/tool.AppImage";
    let (los, mut store) = Los::failing([(run, (1, why))]).store();
    let path = "/home/ann/tool.AppImage";
    known(&mut store, path);
    assert_eq!(store.file_at(Path::new(path)), Some(&Err(why.to_owned())));
    store.take_package(Path::new(path));
    assert!(store.idle() && los.times("losos-packages install") == 0);
}
