use super::*;

#[test]
fn sequences_parse_and_print() {
    let keys = Keys::parse("super+w  left").unwrap();
    assert_eq!(keys.to_string(), "Super+W Left");
    assert_eq!(
        Keys::parse("Ctrl+K, Ctrl+S").unwrap().to_string(),
        "Ctrl+K Ctrl+S"
    );
    // The first chord still needs a modifier; later ones don't.
    assert_eq!(Keys::parse("W Left"), None);
    assert_eq!(Keys::parse("Super+W A B C"), None);
    assert_eq!(Keys::parse("Print").unwrap().to_string(), "Print");
    assert_eq!(Keys::parse("Alt+F10").unwrap().to_string(), "Alt+F10");
    assert_eq!(Keys::parse("Super+/").unwrap().to_string(), "Super+/");
    assert_eq!(
        Keys::parse("Super+, Super+.").unwrap().to_string(),
        "Super+, Super+."
    );
}

#[test]
fn a_prefix_waits_and_a_whole_sequence_resolves() {
    let s = Shortcuts::default();
    let w = Chord::parse("Super+W").unwrap();
    assert_eq!(s.resolve(&[w]), Resolved::Prefix);
    let left = Chord::bare(KeyName::Left);
    assert_eq!(
        s.resolve(&[w, left]),
        Resolved::Shortcut(Shortcut::SnapLeft)
    );
    assert_eq!(
        s.resolve(&[w, Chord::bare(KeyName::Letter('x'))]),
        Resolved::Unbound
    );
    let next: Vec<_> = s.continuations(&[w]).map(|(s, _)| s).collect();
    assert!(next.contains(&Shortcut::SnapTopRight), "{next:?}");
    assert!(!next.contains(&Shortcut::Files));
}

#[test]
fn the_defaults_never_clash() {
    assert_eq!(Shortcuts::default().clashes(), []);
}

#[test]
fn a_chord_that_starts_a_sequence_clashes() {
    let mut s = Shortcuts::default();
    s.set(Shortcut::Close, Keys::parse("Super+W"));
    let clashes = s.clashes();
    assert!(clashes.contains(&Shortcut::Close));
    assert!(clashes.contains(&Shortcut::SnapLeft));
}

#[test]
fn an_old_file_gets_the_new_terminal_and_promote_keys() {
    // What the Settings app saved before the edition line: the old
    // defaults, written out like every other shortcut.
    let old = "shortcut.promote = Super+Enter\nshortcut.terminal = Ctrl+Alt+T\n";
    let (settings, warnings) = crate::Settings::parse(old);
    assert!(warnings.is_empty(), "{warnings:?}");
    let s = settings.shortcuts;
    assert_eq!(s.get(Shortcut::Terminal), Keys::parse("Super+Enter"));
    assert_eq!(s.get(Shortcut::Promote), Keys::parse("Super+Shift+Enter"));
    assert_eq!(s.clashes(), []);
}

#[test]
fn an_old_file_keeps_what_was_chosen() {
    let old = "shortcut.promote = Super+P\nshortcut.terminal = Super+Shift+Enter\n";
    let s = crate::Settings::parse(old).0.shortcuts;
    assert_eq!(s.get(Shortcut::Promote), Keys::parse("Super+P"));
    assert_eq!(s.get(Shortcut::Terminal), Keys::parse("Super+Shift+Enter"));
}

#[test]
fn a_current_file_is_read_as_written() {
    // Once a file carries the edition, the old keys are a choice.
    let mut chosen = Shortcuts::default();
    chosen.set(Shortcut::Terminal, Keys::parse("Ctrl+Alt+T"));
    let text = chosen.to_text();
    assert!(text.starts_with("shortcut.edition = 2\n"), "{text}");
    let mut read = Shortcuts::default();
    read.read_as(1);
    for line in text.lines() {
        let (key, value) = line.split_once(" = ").unwrap();
        assert!(read.set_text(key.strip_prefix("shortcut.").unwrap(), value));
    }
    read.upgrade();
    assert_eq!(read, chosen);
}
