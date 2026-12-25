//! The installed languages, how each names itself, and saving one.

use super::output;

/// A language: a locale and how it names itself.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Language {
    /// The locale, such as `de_DE.UTF-8`.
    pub locale: String,
    /// Its name in its own language, such as `Deutsch (Deutschland)`; the
    /// locale itself when derisk does not know one.
    pub name: String,
}

/// Native names, by locale without its encoding. These are the languages
/// LosOS installs locales for; anything else installed still shows, under
/// its code. Japanese, Korean and Chinese are named in English: the setup
/// runs before a font with their glyphs could be chosen.
const NAMES: &[(&str, &str)] = &[
    ("cs_CZ", "Čeština"),
    ("da_DK", "Dansk"),
    ("de_AT", "Deutsch (Österreich)"),
    ("de_CH", "Deutsch (Schweiz)"),
    ("de_DE", "Deutsch (Deutschland)"),
    ("el_GR", "Ελληνικά"),
    ("en_AU", "English (Australia)"),
    ("en_CA", "English (Canada)"),
    ("en_GB", "English (United Kingdom)"),
    ("en_IE", "English (Ireland)"),
    ("en_IN", "English (India)"),
    ("en_US", "English (United States)"),
    ("es_ES", "Español (España)"),
    ("es_MX", "Español (México)"),
    ("fi_FI", "Suomi"),
    ("fr_CA", "Français (Canada)"),
    ("fr_FR", "Français (France)"),
    ("hu_HU", "Magyar"),
    ("it_IT", "Italiano"),
    ("ja_JP", "Japanese"),
    ("ko_KR", "Korean"),
    ("nb_NO", "Norsk bokmål"),
    ("nl_NL", "Nederlands"),
    ("pl_PL", "Polski"),
    ("pt_BR", "Português (Brasil)"),
    ("pt_PT", "Português (Portugal)"),
    ("ro_RO", "Română"),
    ("ru_RU", "Русский"),
    ("sk_SK", "Slovenčina"),
    ("sv_SE", "Svenska"),
    ("tr_TR", "Türkçe"),
    ("uk_UA", "Українська"),
    ("zh_CN", "Chinese (China)"),
    ("zh_TW", "Chinese (Taiwan)"),
];

/// The native name of `locale`, if derisk knows it.
#[must_use]
pub fn language_name(locale: &str) -> Option<&'static str> {
    let base = locale.split(['.', '@']).next().unwrap_or(locale);
    NAMES.iter().find(|(l, _)| *l == base).map(|(_, n)| *n)
}

/// The UTF-8 locales in `locale -a` or `localectl list-locales` output, as
/// languages, sorted by name. `C.UTF-8` is left out: it is no one's
/// language. glibc's `xx_YY.utf8` spelling is written `xx_YY.UTF-8`, as
/// localectl and homectl are given it.
pub fn languages(list_locales: &str) -> Vec<Language> {
    let mut out: Vec<Language> = list_locales
        .lines()
        .map(str::trim)
        .filter(|l| {
            let upper = l.to_ascii_uppercase();
            let charset = upper.split('@').next().unwrap_or_default();
            let utf8 = matches!(charset.rsplit_once('.'), Some((_, "UTF-8" | "UTF8")));
            utf8 && !upper.starts_with("C.")
        })
        .map(|locale| {
            let locale = match locale.split_once('.') {
                Some((base, rest)) => match rest.split_once('@') {
                    Some((_, modifier)) => format!("{base}.UTF-8@{modifier}"),
                    None => format!("{base}.UTF-8"),
                },
                None => locale.to_owned(),
            };
            Language {
                name: language_name(&locale).unwrap_or(&locale).to_owned(),
                locale,
            }
        })
        .collect();
    out.sort_by(|a, b| {
        sort_key(&a.name)
            .cmp(&sort_key(&b.name))
            .then_with(|| a.locale.cmp(&b.locale))
    });
    out.dedup_by(|a, b| a.locale == b.locale);
    out
}

/// The plain letter under a Latin letter with a diacritic, for the letters
/// European names use; anything else unchanged.
#[must_use]
pub fn fold_accent(c: char) -> char {
    const FROM: &str = "àáâãäåāăąçćčďđèéêëēėęěìíîïīįłľĺñńňòóôõöøōőŕřśšşťţùúûüūůűųýÿźżž";
    const TO: &str = "aaaaaaaaacccddeeeeeeeeiiiiiilllnnnoooooooorrsssttuuuuuuuuyyzzz";
    FROM.chars()
        .position(|f| f == c)
        .and_then(|i| TO.chars().nth(i))
        .unwrap_or(c)
}

/// How a name sorts: lowercase, accents dropped, so Čeština sits with the
/// Cs rather than after Z.
fn sort_key(name: &str) -> String {
    name.chars()
        .flat_map(char::to_lowercase)
        .map(fold_accent)
        .collect()
}

/// The installed languages, from `locale -a` or `localectl list-locales`.
#[must_use]
pub fn installed_languages() -> Vec<Language> {
    // glibc's own list first: it reads the archive `LOCALE_ARCHIVE` names,
    // which is where NixOS keeps it. localectl only looks under
    // /usr/lib/locale, so it is the fallback for systems that use that.
    let from_glibc = languages(&output(&["locale", "-a"]));
    if from_glibc.is_empty() {
        languages(&output(&["localectl", "list-locales", "--no-pager"]))
    } else {
        from_glibc
    }
}

/// The command that saves `locale` as the system's language.
#[must_use]
pub fn set_locale_argv(locale: &str) -> Vec<String> {
    vec![
        "localectl".into(),
        "set-locale".into(),
        format!("LANG={locale}"),
    ]
}
