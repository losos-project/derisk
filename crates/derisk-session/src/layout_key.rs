//! Keysyms as the keys shortcuts are written in.

use derisk_actions::keys::Key;
use derisk_geom::snap::Direction;
use derisk_settings_model::KeyName;
use mcsapi_compositor::Keysym;

/// Layout-independent key for shortcuts, from the unmodified keysym.
pub(super) fn layout_key(sym: Keysym) -> Option<Key> {
    let other = Key::Other;
    Some(match sym {
        Keysym::Left => Key::Arrow(Direction::Left),
        Keysym::Right => Key::Arrow(Direction::Right),
        Keysym::Up => Key::Arrow(Direction::Up),
        Keysym::Down => Key::Arrow(Direction::Down),
        Keysym::Return | Keysym::KP_Enter | Keysym::Linefeed => Key::Enter,
        Keysym::Tab | Keysym::ISO_Left_Tab => Key::Tab,
        Keysym::Escape => Key::Escape,
        Keysym::space => Key::Space,
        Keysym::BackSpace => other(KeyName::Backspace),
        Keysym::Delete | Keysym::KP_Delete => other(KeyName::Delete),
        Keysym::Home => other(KeyName::Home),
        Keysym::End => other(KeyName::End),
        Keysym::Prior => other(KeyName::PageUp),
        Keysym::Next => other(KeyName::PageDown),
        Keysym::Print | Keysym::Sys_Req => other(KeyName::Print),
        _ if (Keysym::F1.raw()..=Keysym::F12.raw()).contains(&sym.raw()) => {
            let number = sym.raw() - Keysym::F1.raw() + 1;
            other(KeyName::Function(u8::try_from(number).ok()?))
        }
        _ => {
            let c = sym.key_char()?.to_ascii_lowercase();
            match c {
                '0'..='9' => Key::Digit(c as u8 - b'0'),
                'a'..='z' => Key::Letter(c),
                // Shifted, these are `?`, `<`, `>`, `_` and `+` on US
                // layouts; the chord names the key, so map them back.
                '/' | '?' => other(KeyName::Slash),
                ',' | '<' => other(KeyName::Comma),
                '.' | '>' => other(KeyName::Period),
                '-' | '_' => other(KeyName::Minus),
                '=' | '+' => other(KeyName::Equal),
                _ => return None,
            }
        }
    })
}
