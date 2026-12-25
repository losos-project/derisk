//! Chords as they are written.

#[test]
fn chords_parse_and_clash() {
    use derisk_settings_model::{Chord, KeyName, Keys, Modifier, Shortcut, Shortcuts};
    let chord = Chord::parse("shift + SUPER + m").unwrap();
    let held = [Modifier::Super, Modifier::Shift];
    assert_eq!(chord.held, held.into_iter().collect());
    assert_eq!(chord.key, KeyName::Letter('m'));
    assert_eq!(chord.to_string(), "Super+Shift+M");
    // A plain key would steal typing from apps.
    assert_eq!(Chord::parse("Shift+M"), None);
    assert_eq!(Chord::parse("Super+Super+M"), None);
    assert_eq!(Chord::parse("Super+F13"), None);
    let mut shortcuts = Shortcuts::default();
    assert_eq!(shortcuts.clashes().len(), 0);
    shortcuts.set(Shortcut::Close, Keys::parse("Super+F"));
    assert_eq!(shortcuts.clashes(), [Shortcut::Close, Shortcut::Float]);
    // The first in the list keeps the chord until the clash is fixed.
    assert_eq!(
        shortcuts.lookup(Chord::parse("Super+F").unwrap()),
        Some(Shortcut::Close)
    );
}
