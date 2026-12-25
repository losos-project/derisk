use mcsapi_compositor::a11y::{Element, Origin};

use super::*;

#[test]
fn password_fields_and_managers_are_black_and_text_is_checked() {
    use derisk_redact::{Hint, Kind, Rect};
    let element = |id, role, name: &str, window, (x, y, w, h)| Element {
        id,
        parent: None,
        role,
        name: name.into(),
        value: None,
        description: None,
        bounds: Some(mcsapi::Geometry::new((x, y).into(), (w, h).into())),
        window: WindowId::new(window),
        origin: Origin::Window,
        focused: false,
        disabled: false,
        toggled: None,
        selected: None,
        expanded: None,
        actions: Vec::new(),
        children: Vec::new(),
    };
    let mut field = element(3, Role::PasswordInput, "Password", 1, (10, 10, 100, 20));
    field.value = Some("••••".into());
    let snapshot = Snapshot {
        elements: vec![
            element(
                1,
                Role::Window,
                "me@example.org - Mail",
                1,
                (0, 0, 400, 300),
            ),
            element(2, Role::Window, "Vault", 2, (400, 0, 400, 300)),
            field,
            element(
                4,
                Role::Label,
                "Signed in as me@example.org",
                1,
                (-5, 40, 100, 20),
            ),
            element(5, Role::Label, "Off screen", 1, (-50, 40, 20, 20)),
        ],
        focus: None,
    };
    let app = |w: WindowId| {
        Some(match w.get() {
            2 => "org.keepassxc.KeePassXC".to_owned(),
            _ => "org.example.mail".to_owned(),
        })
    };
    let rect = |x, y, width, height| Rect {
        x,
        y,
        width,
        height,
    };
    let hints = redaction_hints(&snapshot, app);
    assert_eq!(
        hints,
        [
            Hint::Secret {
                rect: rect(400, 0, 400, 300),
                kind: Kind::Window
            },
            Hint::Secret {
                rect: rect(10, 10, 100, 20),
                kind: Kind::Password
            },
            Hint::Text {
                rect: rect(0, 40, 95, 20),
                text: "Signed in as me@example.org".into()
            },
        ]
    );
    assert_eq!(
        scale_hints(hints, 1.5)[1],
        Hint::Secret {
            rect: rect(15, 15, 150, 30),
            kind: Kind::Password
        }
    );
}
