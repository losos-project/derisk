//! The sections a category page is split into.

use super::Category;
use crate::appstream::Component;

/// The sections of `category` that `app` is in: its additional categories
/// that belong under it.
pub fn sections(app: &Component, category: Category) -> impl Iterator<Item = &str> {
    app.categories
        .iter()
        .map(String::as_str)
        .filter(move |name| Category::related(name).contains(&category))
}

/// A section's name as shown: `ArcadeGame` is "Arcade", `2DGraphics` "2D
/// Graphics", `WebBrowser` "Web Browsers".
#[must_use]
pub fn section_name(name: &str) -> String {
    let named = match name {
        "AudioVideoEditing" => "Editing",
        "IDE" => "IDEs",
        "P2P" => "Peer to Peer",
        "OCR" => "Text Recognition",
        "TV" => "TV",
        "PDA" => "Organisers",
        "IRCClient" => "IRC",
        "RolePlaying" => "Role Playing",
        "Shooter" => "Shooters",
        "WebBrowser" => "Web Browsers",
        "InstantMessaging" => "Messaging",
        "TerminalEmulator" => "Terminals",
        "FileManager" => "File Managers",
        "TextEditor" => "Text Editors",
        "WordProcessor" => "Word Processors",
        "Player" => "Players",
        "Recorder" => "Recorders",
        "Emulator" => "Emulators",
        _ => "",
    };
    if !named.is_empty() {
        return named.to_owned();
    }
    let name = name
        .strip_suffix("Game")
        .filter(|n| !n.is_empty())
        .unwrap_or(name);
    // Splits CamelCase, keeping a run of capitals or digits ("2D", "3D")
    // together with the word it starts.
    let mut out = String::new();
    let chars: Vec<char> = name.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        let next_lower = chars.get(i + 1).is_some_and(|n| n.is_lowercase());
        let prev = i.checked_sub(1).map(|p| chars[p]);
        let boundary = c.is_uppercase()
            && prev.is_some_and(|p| p.is_lowercase() || (p.is_uppercase() && next_lower));
        if boundary {
            out.push(' ');
        }
        out.push(c);
    }
    out
}
