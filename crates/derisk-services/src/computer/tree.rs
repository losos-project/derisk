//! The accessibility tree as agents read it: all of it, a window's, or the
//! elements that match a search.

use derisk_geom::geom::Rect;
use derisk_ipc::ipc::UNTRUSTED_TEXT;
use mcsapi::WindowId;
use mcsapi_compositor::a11y::{Element, Origin, Snapshot};
use serde_json::{Value, json};

use super::{action_name, role::role_name};

fn origin_name(origin: Origin) -> &'static str {
    match origin {
        Origin::Desktop => "desktop",
        Origin::Chrome => "chrome",
        Origin::Window => "window",
        Origin::App => "app",
        Origin::Shell => "shell",
        _ => "other",
    }
}

fn element_json(e: &Element) -> Value {
    let mut v = json!({
        "id": e.id,
        "role": role_name(e.role),
        "name": e.name,
        "origin": origin_name(e.origin),
        "actions": e.actions.iter().filter_map(|a| action_name(*a)).collect::<Vec<_>>(),
    });
    let o = v.as_object_mut().expect("an object");
    if let Some(value) = &e.value {
        o.insert("value".into(), json!(value));
    }
    if let Some(d) = e.description.as_ref().filter(|d| !d.is_empty()) {
        o.insert("description".into(), json!(d));
    }
    if let Some(b) = e.bounds {
        o.insert("bounds".into(), json!(Rect::from(b)));
        o.insert(
            "center".into(),
            json!([b.loc.x + b.size.w / 2, b.loc.y + b.size.h / 2]),
        );
    }
    if let Some(w) = e.window {
        o.insert("window".into(), json!(w.get()));
    }
    if let Some(p) = e.parent {
        o.insert("parent".into(), json!(p));
    }
    for (key, on) in [("focused", e.focused), ("disabled", e.disabled)] {
        if on {
            o.insert(key.into(), json!(true));
        }
    }
    for (key, state) in [
        ("toggled", e.toggled),
        ("selected", e.selected),
        ("expanded", e.expanded),
    ] {
        if let Some(state) = state {
            o.insert(key.into(), json!(state));
        }
    }
    if !e.children.is_empty() {
        o.insert("children".into(), json!(e.children));
    }
    v
}

/// The `tree` result: every element, or one window's.
pub fn tree_json(snapshot: &Snapshot, window: Option<u64>) -> Value {
    let elements: Vec<Value> = snapshot
        .elements
        .iter()
        .filter(|e| window.is_none_or(|w| e.window.map(WindowId::get) == Some(w)))
        .map(element_json)
        .collect();
    json!({
        "elements": elements,
        "focus": snapshot.focus,
        "note": UNTRUSTED_TEXT,
    })
}

/// The `find` result: elements of `role` whose name contains `name`.
pub fn find_json(
    snapshot: &Snapshot,
    role: Option<&str>,
    name: Option<&str>,
    window: Option<u64>,
) -> Value {
    let role = role.map(|r| r.trim().to_ascii_lowercase());
    let name = name.map(str::to_lowercase);
    let elements: Vec<Value> = snapshot
        .elements
        .iter()
        .filter(|e| window.is_none_or(|w| e.window.map(WindowId::get) == Some(w)))
        .filter(|e| role.as_ref().is_none_or(|r| role_name(e.role) == *r))
        .filter(|e| {
            name.as_ref().is_none_or(|n| {
                e.name.to_lowercase().contains(n)
                    || e.value
                        .as_ref()
                        .is_some_and(|v| v.to_lowercase().contains(n))
            })
        })
        .map(element_json)
        .collect();
    json!({"elements": elements, "note": UNTRUSTED_TEXT})
}

#[cfg(test)]
mod tests {
    use mcsapi_compositor::accesskit::{Action, Role};

    use super::*;

    #[test]
    fn find_matches_role_and_part_of_the_name() {
        let element = |id, role, name: &str| Element {
            id,
            parent: None,
            role,
            name: name.into(),
            value: None,
            description: None,
            bounds: Some(mcsapi::Geometry::new((10, 10).into(), (20, 10).into())),
            window: None,
            origin: Origin::Chrome,
            focused: false,
            disabled: false,
            toggled: None,
            selected: None,
            expanded: None,
            actions: vec![Action::Click],
            children: Vec::new(),
        };
        let snapshot = Snapshot {
            elements: vec![
                element(1, Role::Button, "Save file"),
                element(2, Role::Label, "Save"),
            ],
            focus: None,
        };
        let found = find_json(&snapshot, Some("button"), Some("SAVE"), None);
        let elements = found["elements"].as_array().unwrap();
        assert_eq!(elements.len(), 1);
        assert_eq!(elements[0]["id"], 1);
        assert_eq!(elements[0]["center"], json!([20, 15]));
        assert_eq!(elements[0]["actions"], json!(["click"]));
    }
}
