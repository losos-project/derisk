use std::{fs, io::Cursor, path::PathBuf};

use serde_json::json;

use super::{Offer, Packet};
use crate::service::packet::Kind;

/// An empty folder of the test's own.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("derisk-connect-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn offer(name: &str, size: i64) -> Offer {
    let packet = Packet::new(Kind::Share, json!({ "filename": name }));
    Offer::of(&packet.with_payload(1739, size)).unwrap()
}

#[test]
fn a_name_stays_in_its_folder() {
    assert_eq!(offer("photo.jpg", 1).name, "photo.jpg");
    assert_eq!(offer("../../etc/passwd", 1).name, "passwd");
    assert_eq!(offer("C:\\..\\.bashrc\n", 1).name, "bashrc");
    for nothing in ["", "..", "/", " . "] {
        assert_eq!(offer(nothing, 1).name, "file", "{nothing:?}");
    }
    let long = offer(&format!("{}.jpg", "ž".repeat(300)), 1).name;
    assert!(long.len() <= 200 && long.ends_with("ž.jpg"), "{long}");
}

#[test]
fn a_second_file_of_a_name_gets_a_number() {
    let folder = folder("numbers");
    let offer = offer("a.tar", 1);
    let names: Vec<PathBuf> = (0..3).map(|_| offer.place(&folder).unwrap().1).collect();
    let expected = ["a.tar", "a (2).tar", "a (3).tar"].map(|name| folder.join(name));
    assert_eq!(names, expected);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_file_cut_short_is_refused() {
    let folder = folder("lengths");
    let take = |size: i64, sent: &[u8]| {
        let offer = offer("a", size);
        let (file, path) = offer.place(&folder).unwrap();
        let received = offer.receive(&mut Cursor::new(sent), file);
        received.map(|()| fs::read(path).unwrap())
    };
    assert_eq!(take(3, b"abcd").unwrap(), b"abc");
    assert_eq!(take(-1, b"abcd").unwrap(), b"abcd");
    assert!(take(5, b"abcd").is_err());
    fs::remove_dir_all(folder).unwrap();
}
