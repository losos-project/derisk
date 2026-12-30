//! Agents' pointer and keyboard events as compositor input.

use derisk_ipc::ipc::{InputEvent, MouseButton};
use mcsapi_compositor::{Input, Keysym, Modifier, Modifiers};

/// A key chord such as `ctrl+shift+t` or `super+space`.
///
/// # Errors
/// When it names no key, or a key or modifier that is not known.
pub fn parse_chord(chord: &str) -> Result<(Keysym, Modifiers), String> {
    let mut mods = Modifiers::default();
    let parts: Vec<&str> = chord.split('+').map(str::trim).collect();
    let (key, held) = match parts.split_last() {
        // `ctrl++` means Ctrl and the plus key.
        Some((last, rest)) if last.is_empty() && rest.last() == Some(&"") => {
            ("+", &rest[..rest.len() - 1])
        }
        Some((last, rest)) => (*last, rest),
        None => return Err("empty key".into()),
    };
    for m in held {
        mods = mods.with(match m.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => Modifier::Control,
            "alt" => Modifier::Alt,
            "shift" => Modifier::Shift,
            "super" | "logo" | "meta" | "win" | "cmd" => Modifier::Logo,
            other => return Err(format!("unknown modifier {other:?}")),
        });
    }
    let lower = key.to_ascii_lowercase();
    let sym = match lower.as_str() {
        "enter" | "return" => Keysym::Return,
        "tab" => Keysym::Tab,
        "escape" | "esc" => Keysym::Escape,
        "space" => Keysym::space,
        "backspace" => Keysym::BackSpace,
        "delete" | "del" => Keysym::Delete,
        "insert" => Keysym::Insert,
        "home" => Keysym::Home,
        "end" => Keysym::End,
        "pageup" | "page_up" => Keysym::Page_Up,
        "pagedown" | "page_down" => Keysym::Page_Down,
        "up" => Keysym::Up,
        "down" => Keysym::Down,
        "left" => Keysym::Left,
        "right" => Keysym::Right,
        "super" => Keysym::Super_L,
        "menu" => Keysym::Menu,
        other => {
            let mut chars = key.chars();
            match (function_key(other), chars.next(), chars.next()) {
                (Some(sym), ..) => sym,
                // Chords name the unshifted key: ctrl+s, not ctrl+S.
                (None, Some(c), None) => Keysym::from_char(c.to_ascii_lowercase()),
                _ => return Err(format!("unknown key {key:?}")),
            }
        }
    };
    Ok((sym, mods))
}

/// The function key called `f1` to `f12`.
fn function_key(name: &str) -> Option<Keysym> {
    let number: u32 = name.strip_prefix('f')?.parse().ok()?;
    (1..=12)
        .contains(&number)
        .then(|| Keysym::new(Keysym::F1.raw() + number - 1))
}

fn button(b: MouseButton) -> mcsapi_compositor::MouseButton {
    match b {
        MouseButton::Left => mcsapi_compositor::MouseButton::Left,
        MouseButton::Right => mcsapi_compositor::MouseButton::Right,
        MouseButton::Middle => mcsapi_compositor::MouseButton::Middle,
    }
}

/// Compositor input for protocol events; checks every event first, so a
/// bad one leaves nothing half done.
///
/// # Errors
/// When an event names a chord [`parse_chord`] does not know.
pub fn inputs(events: &[InputEvent]) -> Result<Vec<Input>, String> {
    let mut out = Vec::new();
    for event in events {
        match event {
            InputEvent::Move { x, y } => out.push(Input::Move { x: *x, y: *y }),
            InputEvent::Click {
                x,
                y,
                button: b,
                count,
            } => {
                for _ in 0..(*count).clamp(1, 3) {
                    out.push(Input::Click {
                        x: *x,
                        y: *y,
                        button: button(*b),
                    });
                }
            }
            InputEvent::Press { button: b } => out.push(Input::Button {
                button: button(*b),
                pressed: true,
            }),
            InputEvent::Release { button: b } => out.push(Input::Button {
                button: button(*b),
                pressed: false,
            }),
            InputEvent::Scroll { dx, dy } => out.push(Input::Scroll { dx: *dx, dy: *dy }),
            InputEvent::Key { key } => {
                let (sym, mods) = parse_chord(key)?;
                out.push(Input::Key { sym, mods });
            }
            InputEvent::Text { text } => out.push(Input::Text(text.clone())),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chords_parse_with_modifiers() {
        let (sym, mods) = parse_chord("ctrl+shift+T").unwrap();
        assert_eq!(sym, Keysym::t);
        let held = Modifiers::default().with(Modifier::Control);
        assert_eq!(mods, held.with(Modifier::Shift));
        assert_eq!(parse_chord("super+space").unwrap().0, Keysym::space);
        assert_eq!(parse_chord("F5").unwrap().0, Keysym::F5);
        assert_eq!(parse_chord("ctrl++").unwrap().0, Keysym::plus);
        assert!(parse_chord("hyper+x").is_err());
        assert!(parse_chord("nosuchkey").is_err());
    }

    #[test]
    fn bad_input_events_reject_the_whole_batch() {
        let events = [
            InputEvent::Text { text: "a".into() },
            InputEvent::Key {
                key: "nosuchkey".into(),
            },
        ];
        assert!(inputs(&events).is_err());
        let ok = inputs(&[InputEvent::Click {
            x: 1,
            y: 2,
            button: MouseButton::Left,
            count: 2,
        }])
        .unwrap();
        assert_eq!(ok.len(), 2, "a double click is two clicks");
    }
}
