//! Secrets as OCR reads them in small text: a sign lost here, a letter taken
//! for another there. Every reading below is one that ocrs gave.

use derisk_redact::patterns::{Kind, find};

/// `find` gives exactly `secret` in `text`.
fn hides(text: &str, secret: &str, kind: Kind) {
    let found: Vec<(&str, Kind)> = find(text)
        .into_iter()
        .map(|f| (&text[f.range], f.kind))
        .collect();
    assert_eq!(found, [(secret, kind)], "{text}");
}

#[test]
fn labels_without_their_sign() {
    for (text, secret) in [
        ("password \"battery-staple", "battery-staple"),
        ("password  \"battery-staple\"", "battery-staple\""),
        ("passwordbattery\"", "battery\""),
        ("pa?sword: hunter2-horse", "hunter2-horse"),
        ("passwod\"hunter2-horse\"", "hunter2-horse\""),
        ("DB PASSWORD-hunter2-horse", "hunter2-horse"),
        ("DB_PASSWORD=-Tr0ub4dor", "-Tr0ub4dor"),
        ("\"password\": \"hunter2\"", "\"hunter2\""),
    ] {
        hides(text, secret, Kind::Password);
    }
}

#[test]
fn tokens_in_pieces() {
    // Split in two, so that secret scanners don't take it for a real one.
    let token = concat!("gh", "p R8x2Kq9LmZp4Tn7 Vw1Yb3Cd5Ef6Gh0Ij2KlMn");
    hides(token, token, Kind::Key);
}

#[test]
fn addresses_without_their_at_sign() {
    for (text, secret) in [
        (
            "mail ada. lovelace@example. com about the train",
            "ada. lovelace@example. com",
        ),
        (
            "mail ada. lovelaceexample. com about the train",
            "ada. lovelaceexample. com",
        ),
        ("peter @firma. Cz (admin)", "peter @firma. Cz"),
        ("reply to bob.smitheexample.org", "bob.smitheexample.org"),
        ("Signed k?gmail. com", "k?gmail. com"),
        ("jana0losos.sk", "jana0losos.sk"),
        ("Mail Anna: anna@post. example", "anna@post. example"),
        ("anna@mail.studio. xyz", "anna@mail.studio. xyz"),
        ("ask anna@example.com. she knows", "anna@example.com"),
    ] {
        hides(text, secret, Kind::Email);
    }
}

#[test]
fn numbers_read_as_letters() {
    for (text, secret) in [
        ("ssh root@l98.51.100.7", "l98.51.100.7"),
        ("ssh root0198.51.100.7", "198.51.100.7"),
        ("ssh roota49. 12.200.3", "49. 12.200.3"),
        ("server 8.8,4.4 is up", "8.8,4.4"),
    ] {
        hides(text, secret, Kind::Address);
    }
}

#[test]
fn ordinary_text_is_still_left_alone() {
    for text in [
        "the guest checks that password's Argon2id hash",
        "rgba 1,2,3,4",
        "gateway l92.168.1.1",
        "contact us. We answer within a day.",
        "ssh ada@laptop. Then run the update.",
        "open readme.md and main.rs",
        "passwords are kept in the keyring",
        "Forgot password?",
    ] {
        assert!(find(text).is_empty(), "{text}: {:?}", find(text));
    }
}
