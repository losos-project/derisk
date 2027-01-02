//! The shapes secrets have on a screen, as regular expressions.

use std::sync::LazyLock;

use regex::Regex;

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("the patterns are valid")
}

/// The words that say a value is secret, with what may stand between two of
/// them and after them. OCR loses a letter of `password` now and then.
const LABEL: &str = r"(?:p?[a?][s5?]{2}[ ]?w[o0?](?:rd?|d)|pass(?:wd|phrase|code)?|pwd|pin|secret|token|api[ _\-]?key|access[ _\-]?key|private[ _\-]?key|client[ _\-]?secret|authori[sz?]ation|auth|credentials?|cvv|cvc|ssn|iban|card(?:[ _\-]?(?:number|no))?|seed(?:[ _\-]?(?:phrase|words))?|mnemonic|recovery[ _\-]?(?:codes?|phrase|key)|backup[ _\-]?codes?|otp|totp|2fa[ _\-]?code)(?:[ _\-]?(?:id|value|hash|key|secret|token|code|number|no|string|phrase))?";

/// A label and its value: `api key:`, `"password":`, `SECRET_KEY=` and OCR's
/// `GITHUB TOKEN=`, but not `Passed:`. The value runs to the
/// end of the line, which on a screen is where a value ends. In small text OCR
/// drops the `=`, which leaves the value's quote, or a gap of two spaces.
pub(super) static LABELLED: LazyLock<Regex> = LazyLock::new(|| {
    regex(&format!(
        r#"(?i)(?:^|[^a-z]){LABEL}(?:["']?\s*-?[:=]\s*|\s*["“](?-u:\b)|\s{{2,}})(\S.*)"#
    ))
});

/// A password in quotes of which OCR read only the last, and no `=`.
pub(super) static QUOTED: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r#"(?i)(?:^|[^a-z])(?:p?[a?][s5?]{2}[ ]?w[o0?](?:rd?|d)|passphrase)\s*([^\s"'”]{3,}["'”])\S?\s*$"#,
    )
});

/// A shell variable's label, then a `-`, as OCR reads a small `=`.
pub(super) static VARIABLE: LazyLock<Regex> = LazyLock::new(|| {
    regex(r"\b(?:[A-Z0-9]+[ _])*(?:PASSWORD|PASSWD|PASSPHRASE|PASS|SECRET|TOKEN|KEY)[\-~](\S.*)")
});

/// The ends of names that OCR may split from the rest: `example. com`.
const ENDING: &str = r"(?:com|org|net|edu|gov|info|email|cloud|app|dev|io|me|co|ai|eu|us|uk|ie|de|at|ch|fr|be|nl|lu|it|es|pt|pl|cz|sk|hu|ro|bg|si|hr|gr|dk|se|no|fi|ee|lv|lt|ua|ca|au|nz|jp|kr|cn|in|br|mx|ar|za|tr|il)\b";

/// The part before the `@`; OCR puts a space after a dot in it.
const LOCAL: &str = r"(?:[A-Za-z0-9_%+\-]+\. ?)*[A-Za-z0-9._%+\-]+";

/// An address. An ending that is not in `ENDING` may be split off as well,
/// when it is in small letters: a new sentence starts with a capital.
pub(super) static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    let name = r"[A-Za-z0-9\-]+(?:\.[A-Za-z0-9\-]+)*";
    regex(&format!(
        r"{LOCAL} ?@ ?[A-Za-z0-9\-]+(?:\. ?[A-Za-z0-9\-]+)*\. ?(?i:{ENDING})|{LOCAL}@{name}\. [a-z]{{2,}}\b|{LOCAL} ?@ ?{name}\.[A-Za-z]{{2,}}"
    ))
});

/// An address whose `@` OCR read as something else, which it often does:
///
/// - as a character that no name has between two small letters;
/// - as any letter or as nothing, before the name of a mail provider;
/// - the same behind a word that says an address follows.
pub(super) static EMAIL_MISREAD: LazyLock<Regex> = LazyLock::new(|| {
    let domain = format!(r"[a-z0-9\-]*(?:\. ?[a-z0-9\-]+)*\. ?{ENDING}");
    let providers = "(?:gmail|googlemail|outlook|hotmail|icloud|yahoo|protonmail|proton|fastmail|tutanota|gmx|zoho|seznam|azet|centrum|zoznam)";
    regex(&format!(
        r"{LOCAL}[a-z][?0GQ&©][a-z]{domain}|[A-Za-z0-9._%+\-]+[A-Za-z0-9?]{providers}\. ?{ENDING}|(?i:\b(?:(?:e-?)?mail|author|b?cc|contact|account|reply to|signed in as)):?\s+[<]?((?:[A-Za-z0-9_%+\-]+\. ?)+{ENDING})"
    ))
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

/// GitHub's tokens again, where OCR put spaces into one or misread its
/// prefix. What it matches is a token only if it looks random.
pub(super) static BROKEN: LazyLock<Regex> =
    LazyLock::new(|| regex(r"\bgh[a-z?][ _\-]{1,3}(?:[A-Za-z0-9?$_\-] ?){30,40}"));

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
/// as `roote203.0.113.42` or `root0203.0.113.42`. In small text it reads `1`
/// as `l` or `I`, a dot as a comma, and a space after a dot.
pub(super) static IPV4: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"(?:^|[^\d.]|[A-Za-z]0)((?:[\dlIO]{1,3}(?:\. ?|,)){3}[\dlIO]{1,3})(?:$|[^\d.]|\.(?:$|\D))",
    )
});

/// A global unicast IPv6 address (`2000::/3`) with at least three colons, so
/// a time such as 12:30:45 never matches.
pub(super) static IPV6: LazyLock<Regex> =
    LazyLock::new(|| regex(r"(?i)\b[23][0-9a-f]{3}(?::[0-9a-f]{0,4}){3,7}\b"));
