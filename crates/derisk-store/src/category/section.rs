//! The sections a category page is split into.

use super::Category;
use crate::appstream::Component;
use derisk_words::t;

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
        "AudioVideoEditing" => t!("Editing"),
        "IDE" => "IDEs",
        "P2P" => t!("Peer to Peer"),
        "OCR" => t!("Text Recognition"),
        "TV" => "TV",
        "PDA" => t!("Organisers"),
        "IRCClient" => "IRC",
        "RolePlaying" => t!("Role Playing"),
        "Shooter" => t!("Shooters"),
        "WebBrowser" => t!("Web Browsers"),
        "InstantMessaging" => t!("Messaging"),
        "TerminalEmulator" => t!("Terminals"),
        "FileManager" => t!("File Managers"),
        "TextEditor" => t!("Text Editors"),
        "WordProcessor" => t!("Word Processors"),
        "Player" => t!("Players"),
        "Recorder" => t!("Recorders"),
        "Emulator" => t!("Emulators"),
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
