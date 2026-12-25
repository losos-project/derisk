//! The shapes secrets have on a screen, as regular expressions.

use std::sync::LazyLock;

use regex::Regex;

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("the patterns are valid")
}

/// A word that says the value after it is secret, then `:` or `=`.
/// `GITHUB_TOKEN=`, `api key:` and `SECRET_KEY=` count, and so does OCR's
/// `GITHUB TOKEN=`, but not `Passed:` or `Pinned:`; the value runs to the
/// end of the line, which on a screen is where a value ends.
pub(super) static LABELLED: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"(?i)(?:^|[^a-z])(?:pass(?:word|wd|phrase|code)?|pwd|pin|secret|token|api[ _\-]?key|access[ _\-]?key|private[ _\-]?key|client[ _\-]?secret|authori[sz]ation|auth|credentials?|cvv|cvc|ssn|iban|card(?:[ _\-]?(?:number|no))?|seed(?:[ _\-]?(?:phrase|words))?|mnemonic|recovery[ _\-]?(?:codes?|phrase|key)|backup[ _\-]?codes?|otp|totp|2fa[ _\-]?code)(?:[ _\-]?(?:id|value|hash|key|secret|token|code|number|no|string|phrase))?\s*[:=]\s*(\S.*)",
    )
});

pub(super) static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    regex(r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9\-]+(?:\.[A-Za-z0-9\-]+)*\.[A-Za-z]{2,}")
});

/// 13 to 19 digits, optionally in groups split by spaces or dashes.
pub(super) static CARD: LazyLock<Regex> = LazyLock::new(|| regex(r"\b\d(?:[ \-]?\d){12,18}\b"));

/// Four groups of four digits: a card as cards print it, whether or not
/// OCR read every digit right, so it is not held to Luhn.
pub(super) static CARD_GROUPS: LazyLock<Regex> =
    LazyLock::new(|| regex(r"\b\d{4}[ \-]\d{4}[ \-]\d{4}[ \-]\d{1,7}\b"));

pub(super) static IBAN: LazyLock<Regex> =
    LazyLock::new(|| regex(r"\b[A-Z]{2}\d{2}(?: ?[A-Z0-9]{4}){2,7}(?: ?[A-Z0-9]{1,3})?\b"));

/// Version 3 is 56 base32 characters, version 2 was 16; OCR may misread a
/// few, so any letters and digits of about that length before `.onion`.
pub(super) static ONION: LazyLock<Regex> =
    LazyLock::new(|| regex(r"(?i)\b[a-z0-9?]{16,60}\.onion\b"));

/// Credentials that announce themselves with a prefix: GitHub, GitLab,
/// Slack, Stripe, OpenAI and Anthropic (`sk-`), Hugging Face, npm, PyPI,
/// Shopify, DigitalOcean, age. The separator is optional because OCR reads
/// `_` as a space or not at all.
pub(super) static PREFIXED: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"\b(?:gh[pousr]|github_pat|glpat|xox[abeprs]|sk|pk|rk|sk_live|sk_test|pk_live|rk_live|hf|npm|pypi|shp(?:at|ss|ca|pa)|dop_v1|AGE-SECRET-KEY-1)[ _\-]?[A-Za-z0-9_\-]{16,}",
    )
});

/// AWS access key IDs, Google API keys and JSON web tokens. A PEM or
/// OpenSSH private key's `BEGIN` line says nothing secret; its body is
/// random enough for [`random`](super::checks::random).
pub(super) static KNOWN: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"\b(?:AKIA|ASIA|AGPA|AIDA|AROA)[A-Z0-9]{16}\b|\bAIza[0-9A-Za-z_\-]{30,}|\beyJ[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}(?:\.[A-Za-z0-9_\-]*)?",
    )
});

/// A run of characters a random token is made of. `?` is in it because OCR
/// writes it for a character it could not read, which in a random token is
/// most of them.
pub(super) static RUN: LazyLock<Regex> = LazyLock::new(|| regex(r"[A-Za-z0-9+/=_\-?]{20,}"));

/// Bech32 Bitcoin addresses and Ethereum addresses; Monero's and legacy
/// Bitcoin's are random enough for [`random`](super::checks::random).
pub(super) static WALLET: LazyLock<Regex> =
    LazyLock::new(|| regex(r"(?i)\bbc1[a-z0-9]{25,87}\b|\b0x[0-9a-fA-F]{40}\b"));

/// A `+`, a country code and 8 to 15 digits in all.
pub(super) static PHONE: LazyLock<Regex> =
    LazyLock::new(|| regex(r"\+\d{1,3}[ \-.]?\(?\d{1,4}\)?(?:[ \-.]?\d{2,4}){2,5}"));

/// Four numbers with dots. No `\b` in front: OCR reads `root@203.0.113.42`
/// as `roote203.0.113.42`.
pub(super) static IPV4: LazyLock<Regex> =
    LazyLock::new(|| regex(r"(?:^|[^\d.])((?:\d{1,3}\.){3}\d{1,3})(?:$|[^\d.])"));

/// A global unicast IPv6 address (`2000::/3`) with at least three colons, so
/// a time such as 12:30:45 never matches.
pub(super) static IPV6: LazyLock<Regex> =
    LazyLock::new(|| regex(r"(?i)\b[23][0-9a-f]{3}(?::[0-9a-f]{0,4}){3,7}\b"));
