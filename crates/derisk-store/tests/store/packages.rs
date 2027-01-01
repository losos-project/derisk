//! Package files of every system, which LosOS's program hands over.

use std::path::Path;

use derisk_store::{Handing, Page, StoreModel};

use super::{fake::Fake, los::Los};

const OFFICE: &str = "/home/ann/Downloads/office.iso";

fn known(store: &mut StoreModel, path: &str) {
    store.open_package(Path::new(path));
    Fake::until(store, "what the package is", |s| {
        s.file_at(Path::new(path)).is_some()
    });
}

fn handed(store: &mut StoreModel, path: &str) {
    Fake::until(store, "what came of it", |s| {
        matches!(s.handing(Path::new(path)), Handing::Done(_))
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
    handed(&mut store, OFFICE);
    assert!(los.has_run(&format!("losos-packages install {OFFICE}")));
    let done = "Opened office.iso in Windows".to_owned();
    assert_eq!(store.handing(Path::new(OFFICE)), Handing::Done(Ok(done)));
    assert!(store.takes_package(Path::new(OFFICE)), "open it once more");
}

#[test]
fn a_system_that_is_not_set_up_is_not_waited_for() {
    let (los, mut store) = Los::default().store();
    let path = "/home/ann/tool.deb";
    known(&mut store, path);
    let package = store.file_at(Path::new(path)).unwrap().clone().unwrap();
    assert_eq!(package.verb(), "Set up Ubuntu");
    store.take_package(Path::new(path));
    store.take_package(Path::new(path));
    handed(&mut store, path);
    store.take_package(Path::new(path));
    assert_eq!(los.times(&format!("losos-packages install {path}")), 1);
    let done = "tool.deb is installed once Ubuntu is set up".to_owned();
    assert_eq!(store.handing(Path::new(path)), Handing::Done(Ok(done)));
}

#[test]
fn a_package_of_another_system_does_not_wait_for_flatpak() {
    let (los, mut store) = Los::default().store();
    known(&mut store, OFFICE);
    store.doing = Some("Fetching the catalogue".into());
    assert!(!store.idle() && store.takes_package(Path::new(OFFICE)));
    store.take_package(Path::new(OFFICE));
    handed(&mut store, OFFICE);
    assert!(los.has_run(&format!("losos-packages install {OFFICE}")));
}

#[test]
fn a_package_that_its_system_refuses_can_be_tried_again() {
    let run = "losos-packages install /home/ann/Downloads/office.iso";
    let (_los, mut store) = Los::failing([(run, (1, "Windows is off."))]).store();
    known(&mut store, OFFICE);
    store.take_package(Path::new(OFFICE));
    handed(&mut store, OFFICE);
    let why = Handing::Done(Err("Windows is off.".to_owned()));
    assert_eq!(store.handing(Path::new(OFFICE)), why);
    assert!(store.takes_package(Path::new(OFFICE)));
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
