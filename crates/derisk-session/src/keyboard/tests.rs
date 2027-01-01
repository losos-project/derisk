use super::*;

#[test]
fn a_layout_added_is_typed_at_once_and_only_once() {
    let one = Keyboard::default().with_groups(&[("sk".into(), "qwerty".into())]);
    let mut keyboard = Layer::new();
    keyboard.saved = one.clone();
    assert!(keyboard.follow(one.clone()).is_none());
    let groups = [one.groups(), vec![("us".into(), String::new())]].concat();
    let two = one.with_groups(&groups);
    let Some(Command::Keymap {
        layout,
        variant,
        options,
    }) = keyboard.follow(two.clone())
    else {
        panic!("the compositor is not told");
    };
    assert_eq!(
        (&*layout, &*variant, &*options),
        ("sk,us", "qwerty,", "grp:caps_toggle")
    );
    assert!(keyboard.follow(two).is_none());
}
