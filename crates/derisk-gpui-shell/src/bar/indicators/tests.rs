//! A menu says only what is so.

use super::{Chip, Indicator, Said};

/// An indicator of Schizo mode that says `label`.
fn chip(label: &str) -> Chip {
    Chip::Indicator(Indicator {
        id: "schizo".into(),
        label: label.into(),
        svg: String::new(),
        percent: Some(10),
        opens: None,
    })
}

#[test]
fn a_menu_holds_while_its_indicator_says_the_same() {
    let chips = [chip("Connecting")];
    assert!(Said::holds("schizo", "Connecting", &chips));
    assert!(!Said::holds("app-updates", "Connecting", &chips));
}

#[test]
fn a_menu_of_a_state_that_has_passed_does_not_hold() {
    assert!(!Said::holds("schizo", "Connecting", &[chip("Connected")]));
    assert!(!Said::holds("schizo", "Connecting", &[]));
}
