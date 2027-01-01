//! What an app's page shows beyond the catalogue.

use std::{io::Cursor, sync::Arc};

use derisk_store::{Facts, Page, Permission, StoreModel, appstream::parse_date};

use super::{fake::Fake, los::Los};

const INFO: &str = "
Paint - Draw

        ID: org.example.Paint
       Ref: app/org.example.Paint/x86_64/stable
   Version: 2.0
  Download: 102.6\u{a0}MB
 Installed: 268.8?MB
   Runtime: org.gnome.Platform/x86_64/51

   Subject: Date: a trap (a3cccc4ecfcc)
      Date: 2026-12-22 19:49:53 +0000
";

const METADATA: &str = "[Application]
name=org.example.Paint
[Context]
shared=ipc;network;
sockets=fallback-x11;wayland;pulseaudio;
devices=dri;
filesystems=xdg-config/gtk-3.0:ro;/tmp;home:ro;xdg-pictures;!host;
[Session Bus Policy]
org.freedesktop.Flatpak=talk
org.freedesktop.secrets=none
[Environment]
devices=all
";

const PAINT: &str = "org.example.Paint";
const SHOT: &str = "https://dl.flathub.org/1_752.png";

fn picture(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    let picture = image::RgbaImage::new(width, height);
    let written = picture.write_to(&mut bytes, image::ImageFormat::Png);
    written.unwrap();
    bytes.into_inner()
}

fn paint(store: &StoreModel) -> derisk_store::App {
    store.apps().get(PAINT).unwrap().clone()
}

#[test]
fn reads_what_flatpak_says_of_an_app() {
    let facts = Facts::parse(INFO, METADATA);
    assert_eq!(facts.download, "102.6 MB");
    assert_eq!(facts.installed, "268.8 MB");
    assert_eq!(facts.runtime, "org.gnome.Platform 51");
    assert_eq!(facts.updated, parse_date("2026-12-22"));
    assert_eq!(
        facts.permissions,
        [
            Permission::Escape,
            Permission::ReadAllFiles,
            Permission::SomeFiles,
            Permission::Network,
            Permission::Sound,
        ]
    );
    assert_eq!(Facts::parse("", ""), Facts::default());
}

#[test]
fn reads_the_sizes_under_both_names_flatpak_gives_them() {
    let newer = INFO
        .replace("  Download:", " Download Size:")
        .replace(" Installed:", "Installed Size:");
    assert_ne!(newer, INFO);
    assert_eq!(Facts::parse(&newer, METADATA), Facts::parse(INFO, METADATA));
}

#[test]
fn the_most_an_app_may_do_covers_the_rest() {
    let all = |context: &str| Permission::all(&format!("[Context]\n{context}\n"));
    let files = "filesystems=xdg-download;home:ro;host;";
    assert_eq!(all(files), [Permission::AllFiles]);
    assert_eq!(all("devices=input;kvm;all;"), [Permission::Devices]);
    let drives = "filesystems=/run/media;/run/udev:ro;";
    assert_eq!(all(drives), [Permission::SomeFiles]);
}

#[test]
fn asks_flatpak_once_for_what_a_page_shows() {
    let (fake, mut store) = Arc::new(Fake::default()).loaded();
    fake.answer("remote-info --system flathub", Ok(INFO));
    fake.answer("remote-info --system --show-metadata", Ok(METADATA));
    let app = paint(&store);
    assert_eq!(store.facts_of(&app), None);
    for _ in 0..3 {
        store.ask_facts(&app);
    }
    assert!(store.waiting());
    Fake::until(&mut store, "facts", |store| !store.waiting());
    assert_eq!(store.facts_of(&app).unwrap().download, "102.6 MB");
    store.ask_facts(&app);
    assert_eq!(fake.times("remote-info"), 2);
    assert!(fake.has_run("remote-info --system flathub app/org.example.Paint/x86_64/stable"));
}

#[test]
fn asks_again_on_the_next_visit_when_flathub_did_not_answer() {
    let (fake, mut store) = Arc::new(Fake::default()).loaded();
    fake.answer("remote-info", Err("no network"));
    let app = paint(&store);
    store.ask_facts(&app);
    Fake::until(&mut store, "a failure", |store| !store.waiting());
    store.ask_facts(&app);
    assert_eq!(fake.times("remote-info"), 1);
    store.go(Page::App(PAINT.to_owned()));
    store.ask_facts(&app);
    Fake::until(&mut store, "a failure", |store| !store.waiting());
    assert_eq!(fake.times("remote-info"), 2);
}

#[test]
fn screenshots_come_with_the_icons_and_go_with_the_page() {
    let fake = Fake::default();
    fake.files
        .lock()
        .unwrap()
        .push(("1_752.png", picture(1280, 2560)));
    let (_fake, mut store) = Arc::new(fake).loaded();
    let app = paint(&store);
    assert_eq!(app.component.screenshots[0], SHOT);
    for _ in 0..2 {
        store.ask_screenshot(&app, SHOT);
        let mut pictures = Vec::new();
        while store.waiting() {
            pictures.extend(store.receive().1);
        }
        let [(address, Some(image))] = pictures.as_slice() else {
            panic!("not one picture: {pictures:?}");
        };
        // Smaller, and as tall for its width as it was.
        assert_eq!((address.as_str(), image.dimensions()), (SHOT, (640, 1280)));
        // Kept for as long as the page is open.
        store.ask_screenshot(&app, SHOT);
        assert!(!store.waiting());
        store.go(Page::Installed);
        store.back();
    }
}

#[test]
fn another_stores_screenshots_come_the_way_the_person_chose() {
    let (los, mut store) = Los::default().store();
    let app = store
        .apps()
        .get("fdroid/org.example.vault")
        .unwrap()
        .clone();
    let address = "https://f-droid.org/repo/1.png";
    store.ask_screenshot(&app, address);
    Fake::until(&mut store, "the screenshot", |store| !store.waiting());
    assert!(los.has_run(&format!("losos-catalogues screenshot fdroid {address}")));
}
