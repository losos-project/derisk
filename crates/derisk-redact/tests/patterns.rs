//! What counts as a secret in a line of text, and what does not.

use derisk_redact::patterns::{Kind, find};

/// The secrets `find` returns, as text, with kinds.
fn found(text: &str) -> Vec<(&str, Kind)> {
    find(text)
        .into_iter()
        .map(|f| (&text[f.range], f.kind))
        .collect()
}

#[test]
fn emails() {
    assert_eq!(
        found("Signed in as matus.example@proton.me"),
        [("matus.example@proton.me", Kind::Email)]
    );
}

#[test]
fn labelled_values_run_to_the_end_of_the_line() {
    assert_eq!(
        found("Password: hunter2-Correct-Horse"),
        [("hunter2-Correct-Horse", Kind::Password)]
    );
    assert_eq!(found("pin=1234"), [("1234", Kind::Password)]);
    // OCR's reading of `GITHUB_TOKEN=ghp_…`, underscores gone.
    assert_eq!(
        found("export GITHUB TOKEN=ghp R8x2Ka9LmZD4Tn7VW1Yb3Cd5Ef6GhOIi2KlMn"),
        [("ghp R8x2Ka9LmZD4Tn7VW1Yb3Cd5Ef6GhOIi2KlMn", Kind::Key)]
    );
    assert_eq!(
        found("IBAN: SK31 1200 0000 1987 4263 7541"),
        [("SK31 1200 0000 1987 4263 7541", Kind::Iban)]
    );
}

#[test]
fn words_that_merely_contain_a_label_are_not_labels() {
    assert_eq!(found("Compass: north").len(), 0);
    assert_eq!(found("Spinning: yes").len(), 0);
    assert_eq!(found("Passed: 12, Pinned: 3, Author: Matus").len(), 0);
}

#[test]
fn card_numbers() {
    assert_eq!(
        found("Card 4111 1111 1111 1111 exp 09/29"),
        [("4111 1111 1111 1111", Kind::Card)]
    );
    assert_eq!(
        found("4111111111111111"),
        [("4111111111111111", Kind::Card)]
    );
    // Not Luhn and not grouped like a card: an order number.
    assert_eq!(found("Order 1234567890123").len(), 0);
}

#[test]
fn ibans_are_checked() {
    assert_eq!(
        found("pay to SK31 1200 0000 1987 4263 7541 today"),
        [("SK31 1200 0000 1987 4263 7541", Kind::Iban)]
    );
    assert_eq!(
        found("GB82WEST12345698765432"),
        [("GB82WEST12345698765432", Kind::Iban)]
    );
    assert_eq!(found("GB00WEST12345698765432").len(), 0);
}

#[test]
fn keys() {
    // Made-up keys, each split in two so that secret scanners reading
    // this file don't take them for real ones.
    for key in [
        concat!("gh", "p_R8x2Kq9LmZp4Tn7Vw1Yb3Cd5Ef6Gh0Ij2KlMn"),
        concat!("sk", "-ant-api03-Xk2Lm9Pq7Rs4Tu1Vw8Yz3Ab6Cd"),
        concat!("AK", "IAIOSFODNN7EXAMPLE"),
        concat!("AI", "zaSyD-9tSrke72PouQMnMX-a7eZSW0jkFMBWY"),
        concat!("xo", "xb-1234567890-abcdefghijklmnop"),
        "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U",
        "b3BlbnNzaC1rZXktdjEAAAAABG5vbmUAAAAEbm9uZQAAAAAAAAABAAAAMwAAAAtzc2gtZW",
    ] {
        assert_eq!(found(key), [(key, Kind::Key)], "{key}");
    }
}

#[test]
fn unreadable_key_bodies() {
    let body = "b3??bnNzaC1rZXk?d?EAAAAABG5vbmU?????bm9uZ0A???????AB???AMW?A??tzc2atZW";
    assert_eq!(found(body), [(body, Kind::Key)]);
}

#[test]
fn onions_even_misread() {
    for onion in [
        "duckduckgogg42xjoc72x3sjasowoarfbgcmvfimaftt6twagswzczad.onion",
        "duckduckgo42xjoc72x3sjasowoarfbgcmvfimaftt?twagswzczad.onion",
    ] {
        assert_eq!(found(onion), [(onion, Kind::Onion)]);
    }
}

#[test]
fn wallets() {
    assert_eq!(
        found("btc: bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq"),
        [("bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq", Kind::Wallet)]
    );
    // As OCR read it: `bcl…`, so only its randomness gives it away.
    assert_eq!(
        found("otc: bclgarosrrr7xfkvy5643lydnw9re59gtzzwf5mdq"),
        [("bclgarosrrr7xfkvy5643lydnw9re59gtzzwf5mdq", Kind::Key)]
    );
    assert_eq!(
        found("0x52908400098527886E0F7030069857D2E4169EE7"),
        [("0x52908400098527886E0F7030069857D2E4169EE7", Kind::Wallet)]
    );
}

#[test]
fn phones_in_international_form() {
    assert_eq!(
        found("Phone: +421 905 123 456"),
        [("+421 905 123 456", Kind::Phone)]
    );
    assert_eq!(found("+1 2").len(), 0);
}

#[test]
fn public_addresses_only() {
    assert_eq!(
        found("ssh roote203.0.113.42 -p 22"),
        [("203.0.113.42", Kind::Address)]
    );
    assert_eq!(
        found("gateway 192.168.1.1, dns 10.0.0.53, lo 127.0.0.1").len(),
        0
    );
    assert_eq!(
        found("addr 2001:db8:85a3::8a2e:370:7334/64"),
        [("2001:db8:85a3::8a2e:370:7334", Kind::Address)]
    );
    assert_eq!(found("at 12:30:45 on 2026-10-29").len(), 0);
}

#[test]
fn ordinary_text_is_left_alone() {
    for text in [
        "Weather today is sunny with light wind.",
        "build finished in 4.2s, 0 warnings",
        "Screenshot 2026-10-29 17-04.png",
        "/nix/store/0c9wbxfl3rq6vqh5lsh2ffimb8nbhq3j-derisk-0.1.0",
        "123e4567-e89b-12d3-a456-426614174000",
        "XDG_RUNTIME_DIR=/run/user/1000",
        "SomeLongIdentifierNameWithoutDigits",
        "HTTP2ConnectionManagerFactory",
        "/run/user/1000/derisk/screenshots/screen-12.png",
        "commit 3d018204a9eaf323cb96280846ffd62de5077d91",
        "derisk-redact v0.1.0 (crates/derisk-redact)",
        "version 1.2.3 released",
    ] {
        assert!(found(text).is_empty(), "{text}: {:?}", found(text));
    }
}

#[test]
fn overlapping_matches_merge() {
    // The label and the prefixed key both match the same value.
    let text = "token: ghp_R8x2Kq9LmZp4Tn7Vw1Yb3Cd5Ef6Gh0Ij2KlMn";
    assert_eq!(find(text).len(), 1);
}
