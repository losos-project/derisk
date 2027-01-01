use std::collections::BTreeSet;

use super::Tag;

/// The `%{name}`s in a text.
struct Names<'a>(BTreeSet<&'a str>);

impl<'a> Names<'a> {
    fn of(text: &'a str) -> Self {
        let after = text.split("%{").skip(1);
        Self(
            after
                .filter_map(|rest| Some(rest.split_once('}')?.0))
                .collect(),
        )
    }
}

#[test]
fn a_locale_names_a_translation() {
    assert_eq!(Tag::of("de_AT.UTF-8").as_str(), "de-AT");
    assert_eq!(Tag::of("sr_RS@latin").as_str(), "sr-RS");
    assert_eq!(Tag::of("C.UTF-8").as_str(), "en");
    assert_eq!(Tag::of("").as_str(), "en");
}

#[test]
fn text_is_english_until_it_is_translated() {
    assert_eq!(t!("Nobody translates this."), "Nobody translates this.");
    assert_eq!(mark!("Nor this."), "Nor this.");
}

#[test]
fn values_go_where_they_are_named() {
    let name = "%{size}";
    assert_eq!(
        t!("%{name} is %{size} long", name, size = 2 + 2),
        "%{size} is 4 long"
    );
}

#[test]
fn every_translation_has_the_values_of_the_english_text() {
    for (language, english, text) in super::catalogue::Catalogue::all() {
        assert_eq!(
            Names::of(&english).0,
            Names::of(&text).0,
            "{language}: {english:?}"
        );
    }
}
