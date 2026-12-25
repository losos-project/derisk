//! Apps as the palette's plugins see them.

use derisk_plugin::palette::{App, AppAction};

use derisk_desktop::desktop::DesktopEntry;

/// An app as the palette's plugins see it.
#[must_use]
pub fn app(id: &str, name: &str, summary: &str, icon: &str, keywords: &[&str]) -> App {
    App {
        id: id.to_owned(),
        name: name.to_owned(),
        summary: summary.to_owned(),
        icon: icon.to_owned(),
        keywords: format!("{id} {}", keywords.join(" ")),
        actions: Vec::new(),
    }
}

/// An app from its `.desktop` file, with its desktop actions.
#[must_use]
pub fn desktop_app(entry: &DesktopEntry, icon: &str) -> App {
    let summary = if entry.comment.is_empty() {
        &entry.generic_name
    } else {
        &entry.comment
    };
    App {
        id: entry.id.clone(),
        name: entry.name.clone(),
        summary: summary.clone(),
        icon: icon.to_owned(),
        keywords: entry.search_terms(),
        actions: entry
            .actions
            .iter()
            .map(|a| AppAction {
                id: a.id.clone(),
                name: a.name.clone(),
            })
            .collect(),
    }
}
