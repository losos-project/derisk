use super::*;

fn group(layout: &str, variant: &str) -> Group {
    (layout.into(), variant.into())
}

#[test]
fn layouts_come_and_go_and_one_always_stays() {
    let mut ui = KeyboardUi::of(Keyboard::default());
    // Nothing saved is the US layout.
    assert_eq!(ui.groups(), [group("us", "")]);
    assert!(!ui.caps_switches());
    ui.saved = ui.with(Some(group("sk", "qwerty")), None);
    assert_eq!(ui.groups(), [group("us", ""), group("sk", "qwerty")]);
    assert!(ui.caps_switches());
    assert!(!ui.takes(&group("sk", "qwerty")));
    ui.saved = ui.with(None, Some(0));
    assert_eq!(ui.groups(), [group("sk", "qwerty")]);
    ui.remove(0);
    assert!(!ui.saving());
}

#[test]
fn a_keymap_holds_four() {
    let groups = ["us", "sk", "de", "gr"].map(|layout| group(layout, ""));
    let ui = KeyboardUi::of(Keyboard::default().with_groups(&groups));
    assert!(!ui.has_room());
    assert!(!ui.takes(&group("ru", "")));
}
