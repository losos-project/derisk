//! The browser's catalog rows: its tabs, a new tab, and its extensions.

use derisk_palette_sdk::t;
use derisk_palette_sdk::{Category, Entry, View, json};

use crate::{command, registered, text};

/// The catalog: Danube's tabs, a new tab, and its extensions.
#[must_use]
pub fn entries(view: &View) -> Vec<Entry> {
    let Some(data) = registered(view) else {
        return Vec::new();
    };
    let none = Vec::new();
    let tabs = data["tabs"].as_array().unwrap_or(&none);
    let extensions = data["extensions"].as_array().unwrap_or(&none);
    let mut out = Vec::new();
    for tab in tabs {
        let id = text(tab, "id");
        let url = text(tab, "url");
        let title = match text(tab, "title") {
            "" => url,
            title => title,
        };
        if id.is_empty() {
            continue;
        }
        let mut detail = url.to_owned();
        if tab["active"].as_bool() == Some(true) {
            detail = format!("{detail} · {}", t!("current tab"));
        }
        out.push(
            Entry::new(
                Category::Tab,
                "web-browser",
                title,
                &[command(&json!({"op": "activate_tab", "id": id}))],
            )
            .detail(detail)
            .keywords(format!("tab switch {url}")),
        );
        out.push(
            Entry::new(
                Category::Tab,
                "window-close",
                t!("Close Tab: %{title}", title),
                &[command(&json!({"op": "close_tab", "id": id}))],
            )
            .detail(url)
            .keywords("tab close"),
        );
    }
    out.push(
        Entry::new(
            Category::Command,
            "tab-new",
            t!("New Tab"),
            &[command(&json!({"op": "new_tab"}))],
        )
        .detail("Danube")
        .keywords("browser tab web open"),
    );
    for extension in extensions {
        let id = text(extension, "id");
        let name = text(extension, "name");
        if id.is_empty() || name.is_empty() {
            continue;
        }
        let enabled = extension["enabled"].as_bool() == Some(true);
        let (verb, op) = if enabled {
            (t!("Disable"), "disable_extension")
        } else {
            (t!("Enable"), "enable_extension")
        };
        out.push(
            Entry::new(
                Category::Extension,
                "application-x-addon",
                format!("{verb} {name}"),
                &[command(&json!({"op": op, "id": id}))],
            )
            .detail(t!("Danube extension"))
            .keywords(format!("extension addon {id}")),
        );
        if extension["options"].as_bool() == Some(true) {
            out.push(
                Entry::new(
                    Category::Extension,
                    "preferences-system",
                    t!("%{name} Options", name),
                    &[command(&json!({"op": "extension_options", "id": id}))],
                )
                .detail(t!("Danube extension"))
                .keywords(format!("extension addon settings preferences {id}")),
            );
        }
    }
    out
}
