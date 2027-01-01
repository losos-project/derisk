//! The browser: Danube is a bare web view, and its tabs, address entry and
//! extensions live here, in the palette.
//!
//! Danube publishes what it has over derisk's agent socket and acts on what
//! is picked:
//!
//! ```text
//! -> {"method":"register_palette","source":"danube","data":{
//!       "tabs":[{"id":"3","title":"Example","url":"https://example.com","active":true}],
//!       "extensions":[{"id":"bitwarden","name":"Bitwarden","enabled":true,"options":true}]}}
//! <- {"event":"palette","source":"danube","command":{"op":"activate_tab","id":"3"}}
//! ```
//!
//! Commands: `activate_tab`, `close_tab` (with `id`), `new_tab`, `open`
//! (with `url`), `enable_extension`, `disable_extension` and
//! `extension_options` (with `id`).
//!
//! An address typed into the palette opens in Danube when it is running,
//! and with the default browser otherwise.

mod address;
mod catalog;

pub use address::address;
pub use catalog::entries;
use derisk_palette_sdk::t;
use derisk_palette_sdk::{
    Category, Entry, Guest, Hook, Input, Manifest, Position, Value, View, export, json,
};

/// The program whose registration this plugin reads.
const SOURCE: &str = "danube";

struct Browser;

impl Guest for Browser {
    fn describe() -> Manifest {
        Manifest::new("browser", "A browser's tabs, address entry and extensions")
            .hooks(&[Hook::Entries, Hook::Query])
            .inputs(&[Input::Registered])
            .sources(&[SOURCE])
            .categories(&[
                Category::Tab,
                Category::Extension,
                Category::Command,
                Category::Web,
            ])
            .actions(&["palette_command", "open_url"])
    }

    fn entries(view: View) -> Vec<Entry> {
        entries(&view)
    }

    fn query(view: View, text: String) -> Vec<Entry> {
        query(&view, &text).into_iter().collect()
    }
}

/// What Danube registered, if it is running.
fn registered(view: &View) -> Option<Value> {
    let registration = view.registered.iter().find(|r| r.source == SOURCE)?;
    derisk_palette_sdk::serde_json::from_str(&registration.data).ok()
}

fn command(command: &Value) -> Value {
    json!({"action": "palette_command", "source": SOURCE, "command": command})
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

/// The row opening a typed address. One with a scheme, or `localhost`, is
/// plainly an address and goes first; a bare `name.tld` could as well be a
/// file being searched for, so it goes after what the catalog matched.
#[must_use]
pub fn query(view: &View, text: &str) -> Option<Entry> {
    let url = address(text)?;
    let plain = text.contains("://") || text.to_ascii_lowercase().starts_with("localhost");
    let (action, detail) = if registered(view).is_some() {
        (
            command(&json!({"op": "open", "url": url})),
            "Danube".to_owned(),
        )
    } else {
        (
            json!({"action": "open_url", "url": url}),
            t!("Default browser"),
        )
    };
    Some(
        Entry::new(
            Category::Web,
            "web-browser",
            t!("Open %{url}", url),
            &[action],
        )
        .detail(detail)
        .at(if plain {
            Position::Top
        } else {
            Position::Bottom
        }),
    )
}

export!(Browser with_types_in derisk_palette_sdk::bindings);

#[cfg(test)]
mod tests {
    use derisk_palette_sdk::Registration;

    use super::*;

    fn danube() -> View {
        View {
            registered: vec![Registration {
                source: SOURCE.into(),
                data: json!({
                    "tabs": [
                        {"id": "1", "title": "Example", "url": "https://example.com", "active": true},
                        {"id": "2", "title": "", "url": "https://rust-lang.org"},
                    ],
                    "extensions": [
                        {"id": "bitwarden", "name": "Bitwarden", "enabled": true, "options": true},
                    ],
                })
                .to_string(),
            }],
            ..View::default()
        }
    }

    #[test]
    fn tabs_and_extensions_become_rows() {
        let titles: Vec<_> = entries(&danube()).into_iter().map(|e| e.title).collect();
        assert_eq!(
            titles,
            [
                "Example",
                "Close Tab: Example",
                "https://rust-lang.org",
                "Close Tab: https://rust-lang.org",
                "New Tab",
                "Disable Bitwarden",
                "Bitwarden Options",
            ]
        );
        assert!(entries(&View::default()).is_empty());
    }

    #[test]
    fn an_address_opens_in_danube_when_it_runs() {
        let row = query(&danube(), "example.com").unwrap();
        assert_eq!(row.parsed_actions()[0]["command"]["op"], "open");
        let row = query(&View::default(), "example.com").unwrap();
        assert_eq!(row.parsed_actions()[0]["action"], "open_url");
    }
}
