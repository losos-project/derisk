//! Telling a real card number, IBAN, address or random token from text that
//! only has its shape.

use derisk_nearest::Nearest;

/// Whether the digits in `s` pass the Luhn check every card number does.
pub(super) fn luhn(s: &str) -> bool {
    let digits: Vec<u32> = s.chars().filter_map(|c| c.to_digit(10)).collect();
    if !(13..=19).contains(&digits.len()) {
        return false;
    }
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &d)| match i % 2 {
            0 => d,
            _ if d * 2 > 9 => d * 2 - 9,
            _ => d * 2,
        })
        .sum();
    sum.is_multiple_of(10)
}

/// Whether `s` is an IBAN with a valid check (ISO 13616: mod 97).
pub(super) fn iban(s: &str) -> bool {
    let compact: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    if !(15..=34).contains(&compact.len()) {
        return false;
    }
    let rearranged = compact[4..].iter().chain(&compact[..4]);
    let mut rest = 0u32;
    for c in rearranged {
        let Some(n) = c.to_digit(36) else {
            return false;
        };
        rest = if n < 10 {
            (rest * 10 + n) % 97
        } else {
            (rest * 100 + n) % 97
        };
    }
    rest == 1
}

/// Whether `s` is an IPv4 address on the internet: not loopback, private,
/// link-local or unspecified, whose numbers say nothing about anyone.
pub(super) fn public_ipv4(s: &str) -> bool {
    let digits = s.chars().filter(char::is_ascii_digit).count();
    let letters = s.chars().filter(char::is_ascii_alphabetic).count();
    // `1,2,3,4` is a list, and `l.I.O.l` nothing at all.
    if s.matches(',').count() > 1 || letters > digits {
        return false;
    }
    let read = s
        .replace(' ', "")
        .replace(',', ".")
        .replace(['l', 'I'], "1")
        .replace('O', "0");
    let parts: Vec<u32> = read.split('.').filter_map(|p| p.parse().ok()).collect();
    let [a, b, _, _] = parts[..] else {
        return false;
    };
    if parts.iter().any(|&p| p > 255) {
        return false;
    }
    !matches!(
        (a, b),
        (0 | 10 | 127 | 255, _) | (169, 254) | (192, 168) | (172, 16..=31)
    )
}

/// Whether a run of token characters looks random rather than written:
/// letters and digits that keep switching between upper case, lower case
/// and digits, as base62 and base64 do and words, paths, dates and
/// camelCase names don't. A run in one case needs a longer stretch without
/// a separator (an onion address, a hex key, a bech32 address) before it
/// counts, which leaves Nix's 32-character store hashes, UUIDs and Git's
/// 40-digit commit hashes alone.
pub(super) fn random(s: &str) -> bool {
    #[derive(Clone, Copy, Eq, PartialEq)]
    enum Class {
        Upper,
        Lower,
        Digit,
    }
    let class = |c: char| match c {
        'A'..='Z' => Some(Class::Upper),
        'a'..='z' => Some(Class::Lower),
        '0'..='9' => Some(Class::Digit),
        _ => None,
    };
    // How often consecutive letters and digits change class; separators
    // are skipped, so a path's slashes don't make it look random.
    let rate = |s: &str| {
        let classes: Vec<Class> = s.chars().filter_map(class).collect();
        let switches = classes.windows(2).filter(|w| w[0] != w[1]).count();
        let pairs = classes.len().saturating_sub(1).max(1);
        let (switches, pairs): (f32, f32) = (switches.nearest(), pairs.nearest());
        (switches / pairs, classes)
    };
    let unreadable = s.chars().filter(|&c| c == '?').count();
    // A line OCR could barely read, such as a private key's body.
    if s.len() >= 24 && unreadable * 8 >= s.len() {
        return true;
    }
    let (whole, classes) = rate(s);
    let has = |k| classes.contains(&k);
    if !has(Class::Digit) || !(has(Class::Upper) || has(Class::Lower)) {
        return false;
    }
    // Mixed case: random, or as long as a line of base64 (a key's body,
    // whose first line is mostly the `AAAA` of its header) and no name is.
    if has(Class::Upper) && has(Class::Lower) {
        return classes.len() >= 48 || (classes.len() >= 20 && whole >= 0.4);
    }
    s.split(|c: char| !c.is_ascii_alphanumeric() && c != '?')
        .filter(|segment| segment.len() >= 40)
        .filter(|segment| !(segment.len() == 40 && segment.chars().all(|c| c.is_ascii_hexdigit())))
        .any(|segment| rate(segment).0 >= 0.2)
}
