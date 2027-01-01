//! Menus as apps send them.

use super::*;

/// An entry as an app sends it.
fn node(id: i32, props: &[(&str, Variant<'static>)], children: &[Variant<'_>]) -> Node {
    let owned = |value: &Variant<'_>| value.try_to_owned().unwrap();
    let props = props.iter();
    Node {
        id,
        props: props.map(|(k, v)| ((*k).to_owned(), owned(v))).collect(),
        children: children.iter().map(owned).collect(),
    }
}

fn sent(node: Node) -> Variant<'static> {
    let children: Vec<Variant<'static>> = node.children.into_iter().map(Into::into).collect();
    let props: HashMap<String, Variant<'static>> =
        node.props.into_iter().map(|(k, v)| (k, v.into())).collect();
    Variant::new((node.id, props, children))
}

fn item(id: i32, label: &'static str) -> Variant<'static> {
    sent(node(id, &[("label", Variant::new(label))], &[]))
}

fn line(id: i32) -> Variant<'static> {
    sent(node(id, &[("type", Variant::new("separator"))], &[]))
}

#[test]
fn a_menu_reads_as_the_bar_shows_it() {
    let label = |text| ("label", Variant::new(text));
    let more = sent(node(
        5,
        &[label("More"), ("children-display", Variant::new("submenu"))],
        &[item(6, "About")],
    ));
    let hidden = [label("Debug"), ("visible", Variant::Bool(false))];
    let paused = [
        label("_Paused"),
        ("toggle-type", Variant::new("checkmark")),
        ("toggle-state", Variant::I32(1)),
        ("enabled", Variant::Bool(false)),
        ("shortcut", Variant::new(vec![vec!["Control", "P"]])),
    ];
    let root = node(
        0,
        &[],
        &[
            line(1),
            item(2, "_Show losos__box"),
            line(3),
            sent(node(4, &hidden, &[])),
            line(7),
            sent(node(8, &paused, &[])),
            more,
            line(9),
        ],
    );
    let expected = [
        MenuEntry::item("2", "Show losos_box"),
        MenuEntry::Separator,
        MenuEntry::Item {
            id: "8".into(),
            label: "Paused".into(),
            shortcut: Some("Ctrl+P".into()),
            enabled: false,
            mark: Some(MenuMark::Switch(true)),
        },
        MenuEntry::Submenu {
            label: "More".into(),
            entries: vec![MenuEntry::item("6", "About")],
        },
    ];
    assert_eq!(root.entries(), expected);
}

#[test]
fn what_is_no_entry_is_left_out() {
    let odd = OwnedVariant::try_from(Variant::new("not an entry")).unwrap();
    let root = Node {
        children: vec![odd],
        ..Node::default()
    };
    assert_eq!(root.entries(), []);
}
