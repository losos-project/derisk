//! Reading a `.desktop` file.

use super::{
    DESKTOP_NAME, DesktopAction, DesktopEntry,
    value::{list, unescape},
};

impl DesktopEntry {
    /// Parses a `.desktop` file. Returns `None` for anything that is not a
    /// visible-in-derisk application: other types, `Hidden=true`, an
    /// `OnlyShowIn` without derisk or a `NotShowIn` with it, or no `Exec`.
    #[must_use]
    pub fn parse(id: &str, text: &str) -> Option<Self> {
        let mut entry = Self {
            id: id.to_owned(),
            name: String::new(),
            generic_name: String::new(),
            comment: String::new(),
            keywords: Vec::new(),
            icon: String::new(),
            wm_class: String::new(),
            exec: String::new(),
            actions: Vec::new(),
            no_display: false,
            try_exec: String::new(),
            categories: Vec::new(),
        };
        let mut kind = String::new();
        let mut hidden = false;
        let mut shown_here = true;
        let mut action_ids = Vec::new();
        let mut groups: Vec<DesktopAction> = Vec::new();
        // `None` before any group, `Some(None)` in [Desktop Entry],
        // `Some(Some(i))` in action group `i`.
        let mut group: Option<Option<usize>> = None;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                group = if name == "Desktop Entry" {
                    Some(None)
                } else if let Some(action) = name.strip_prefix("Desktop Action ") {
                    groups.push(DesktopAction {
                        id: action.to_owned(),
                        name: String::new(),
                        exec: String::new(),
                    });
                    Some(Some(groups.len() - 1))
                } else {
                    // Unknown groups (X-...) are skipped.
                    Some(Some(usize::MAX))
                };
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            match group {
                Some(None) => match key {
                    "Type" => value.clone_into(&mut kind),
                    "Name" => entry.name = unescape(value),
                    "GenericName" => entry.generic_name = unescape(value),
                    "Comment" => entry.comment = unescape(value),
                    "Keywords" => entry.keywords = list(value),
                    "Icon" => entry.icon = unescape(value),
                    "StartupWMClass" => entry.wm_class = unescape(value),
                    "Exec" => value.clone_into(&mut entry.exec),
                    "NoDisplay" => entry.no_display = value == "true",
                    "Hidden" => hidden = value == "true",
                    "TryExec" => entry.try_exec = unescape(value),
                    "Categories" => entry.categories = list(value),
                    "Actions" => action_ids = list(value),
                    "OnlyShowIn" => {
                        shown_here &= list(value).iter().any(|d| d == DESKTOP_NAME);
                    }
                    "NotShowIn" => {
                        shown_here &= !list(value).iter().any(|d| d == DESKTOP_NAME);
                    }
                    _ => {}
                },
                Some(Some(i)) if i < groups.len() => match key {
                    "Name" => groups[i].name = unescape(value),
                    "Exec" => value.clone_into(&mut groups[i].exec),
                    _ => {}
                },
                _ => {}
            }
        }
        if kind != "Application" || hidden || !shown_here || entry.exec.is_empty() {
            return None;
        }
        if entry.name.is_empty() {
            id.trim_end_matches(".desktop").clone_into(&mut entry.name);
        }
        entry.actions = action_ids
            .iter()
            .filter_map(|id| groups.iter().find(|g| &g.id == id))
            .filter(|a| !a.name.is_empty() && !a.exec.is_empty())
            .cloned()
            .collect();
        Some(entry)
    }
}
