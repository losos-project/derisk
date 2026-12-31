//! What counts as a secret in a line of text.
//!
//! The text is usually OCR's reading of the screen, so every pattern
//! forgives what OCR gets wrong: underscores read as spaces, an `@` read as
//! a letter, a character it could not read at all as `?`. A missed secret
//! is a leak and a false alarm is a black box over something harmless, so
//! where the two pull apart the patterns lean towards blacking out.

mod checks;
mod kind;
mod regexes;

use std::ops::Range;

use checks::{iban, luhn, public_ipv4, random};
use regexes::{
    BROKEN, CARD, CARD_GROUPS, EMAIL, EMAIL_MISREAD, IBAN, IPV4, IPV6, KNOWN, LABELLED, ONION,
    PHONE, PREFIXED, QUOTED, RUN, VARIABLE, WALLET,
};

pub use kind::Kind;

/// A secret found in a text: its bytes and its kind.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Found {
    /// Byte range in the text.
    pub range: Range<usize>,
    /// What it is.
    pub kind: Kind,
}

/// Longest value taken after a word such as "Password:".
const MAX_VALUE: usize = 160;

/// Every secret in `text`, sorted, overlapping ones merged into the first
/// one's kind.
pub fn find(text: &str) -> Vec<Found> {
    let mut found = Vec::new();
    let mut push = |range: Range<usize>, kind| {
        if !range.is_empty() {
            found.push(Found { range, kind });
        }
    };
    let labelled = [&LABELLED, &VARIABLE, &QUOTED];
    for c in labelled.iter().flat_map(|label| label.captures_iter(text)) {
        let Some(value) = c.get(1) else { continue };
        let end = floor_char_boundary(text, (value.start() + MAX_VALUE).min(value.end()));
        push(value.start()..end, labelled_kind(&c[0]));
    }
    for m in KNOWN.find_iter(text).chain(PREFIXED.find_iter(text)) {
        push(m.range(), Kind::Key);
    }
    for m in BROKEN.find_iter(text) {
        if random(&m.as_str().replace(' ', "")) {
            push(m.range(), Kind::Key);
        }
    }
    for m in EMAIL.find_iter(text) {
        push(m.range(), Kind::Email);
    }
    for c in EMAIL_MISREAD.captures_iter(text) {
        push(
            c.get(1).map_or(c.get_match().range(), |m| m.range()),
            Kind::Email,
        );
    }
    for m in ONION.find_iter(text) {
        push(m.range(), Kind::Onion);
    }
    for m in WALLET.find_iter(text) {
        push(m.range(), Kind::Wallet);
    }
    for m in CARD_GROUPS.find_iter(text) {
        push(m.range(), Kind::Card);
    }
    for m in CARD.find_iter(text) {
        if luhn(m.as_str()) {
            push(m.range(), Kind::Card);
        }
    }
    for m in IBAN.find_iter(text) {
        if iban(m.as_str()) {
            push(m.range(), Kind::Iban);
        }
    }
    for m in PHONE.find_iter(text) {
        let digits = m.as_str().chars().filter(char::is_ascii_digit).count();
        if (8..=15).contains(&digits) {
            push(m.range(), Kind::Phone);
        }
    }
    for m in IPV4.captures_iter(text).filter_map(|c| c.get(1)) {
        if public_ipv4(m.as_str()) {
            push(m.range(), Kind::Address);
        }
    }
    for m in IPV6.find_iter(text) {
        push(m.range(), Kind::Address);
    }
    for m in RUN.find_iter(text) {
        if random(m.as_str()) {
            push(m.range(), Kind::Key);
        }
    }
    merge(found)
}

/// The kind a labelled value is, from its label.
fn labelled_kind(label: &str) -> Kind {
    let label = label.to_ascii_lowercase();
    if label.contains("iban") {
        Kind::Iban
    } else if label.contains("card") || label.contains("cvv") || label.contains("cvc") {
        Kind::Card
    } else if [
        "token",
        "key",
        "secret",
        "auth",
        "credential",
        "seed",
        "mnemonic",
        "recovery",
        "backup",
    ]
    .iter()
    .any(|w| label.contains(w))
    {
        Kind::Key
    } else {
        Kind::Password
    }
}

/// Sorts `found` and merges overlapping ranges, keeping the kind of the one
/// that starts first.
fn merge(mut found: Vec<Found>) -> Vec<Found> {
    found.sort_by_key(|f| (f.range.start, std::cmp::Reverse(f.range.end)));
    let mut merged: Vec<Found> = Vec::with_capacity(found.len());
    for f in found {
        match merged.last_mut() {
            Some(last) if f.range.start < last.range.end => {
                last.range.end = last.range.end.max(f.range.end);
            }
            _ => merged.push(f),
        }
    }
    merged
}

fn floor_char_boundary(text: &str, mut i: usize) -> usize {
    while !text.is_char_boundary(i) {
        i -= 1;
    }
    i
}
