//! What the shell reads of a notification's hints.

use derisk_shell::notification_stack::{Hint, Hints, Urgency};

use crate::hints;

#[test]
fn hints_are_read_and_unknown_ones_ignored() {
    let parsed = hints(&[
        ("urgency", Hint::Int(2)),
        ("value", Hint::Int(42)),
        ("resident", Hint::Bool(true)),
        ("transient", Hint::Int(1)),
        ("category", Hint::Str("transfer".into())),
        (
            "desktop-entry",
            Hint::Str("org.danube.Danube.desktop".into()),
        ),
        ("image-data", Hint::Other),
        ("x-kde-origin-name", Hint::Str("ignored".into())),
    ]);
    assert_eq!(
        parsed,
        Hints {
            urgency: Urgency::Critical,
            value: Some(42),
            resident: true,
            transient: true,
            category: Some("transfer".into()),
            desktop_entry: Some("org.danube.Danube".into()),
        }
    );
    assert_eq!(hints(&[]), Hints::default());
}

#[test]
fn odd_hint_values_fall_back() {
    assert_eq!(hints(&[("urgency", Hint::Int(0))]).urgency, Urgency::Low);
    // An unknown level is not promoted to critical.
    assert_eq!(hints(&[("urgency", Hint::Int(7))]).urgency, Urgency::Normal);
    assert_eq!(
        hints(&[("urgency", Hint::Str("2".into()))]).urgency,
        Urgency::Normal
    );
    assert_eq!(hints(&[("value", Hint::Int(250))]).value, Some(100));
    assert_eq!(hints(&[("value", Hint::Int(-5))]).value, Some(0));
    assert_eq!(hints(&[("value", Hint::Str("50".into()))]).value, None);
    assert!(!hints(&[("resident", Hint::Str("yes".into()))]).resident);
    assert_eq!(
        hints(&[("category", Hint::Str(String::new()))]).category,
        None
    );
}
