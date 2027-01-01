//! The rows the machines make: their apps, and starting, showing and
//! shutting them down.

use derisk_palette_sdk::t;
use derisk_palette_sdk::{Category, Entry, Value, View, json};

use crate::{SOURCE, command, text};

/// The catalog: each machine's apps, and starting or shutting it down.
#[must_use]
pub fn entries(view: &View) -> Vec<Entry> {
    let Some(registration) = view.registered.iter().find(|r| r.source == SOURCE) else {
        return Vec::new();
    };
    let Ok(data) = derisk_palette_sdk::serde_json::from_str::<Value>(&registration.data) else {
        return Vec::new();
    };
    let none = Vec::new();
    let mut out = Vec::new();
    // Older sessions published no `show`, and showed everything.
    let show = data["show"].as_bool() != Some(false);
    for machine in data["machines"].as_array().unwrap_or(&none) {
        let name = text(machine, "name");
        if name.is_empty() {
            continue;
        }
        if !show {
            if machine["service"].as_bool() == Some(true) {
                out.extend(hidden_apps(machine, name));
            }
            continue;
        }
        // The label goes in the search terms, so "blue" finds the machine
        // whose windows are drawn blue.
        let label = text(machine, "label");
        let running = machine["running"].as_bool() == Some(true);
        let service = machine["service"].as_bool() == Some(true);
        if !running && !service {
            out.push(
                Entry::new(
                    Category::Command,
                    "media-playback-start",
                    t!("Start %{name}", name),
                    &[command(&json!({"op": "start", "machine": name}))],
                )
                .detail(t!("Virtual machine"))
                .keywords(format!("machine vm boot run {label}")),
            );
        }
        let detail = if running {
            t!("Opens in the %{name} machine", name)
        } else {
            t!("Starts the %{name} machine and opens there", name)
        };
        for app in machine["apps"].as_array().unwrap_or(&none) {
            let (id, app_name) = (text(app, "id"), text(app, "name"));
            if id.is_empty() || app_name.is_empty() {
                continue;
            }
            out.push(
                Entry::new(
                    Category::App,
                    "computer",
                    t!("%{app_name} in %{name}", app_name, name),
                    &[command(&json!({"op": "open", "machine": name, "app": id}))],
                )
                .detail(detail.clone())
                .keywords(format!("{id} machine vm {label}")),
            );
        }
        if !running || service {
            continue;
        }
        // The session shows a running machine's screen by itself; this is
        // for after its window was closed.
        if machine["screen"].as_bool() == Some(true) {
            out.push(
                Entry::new(
                    Category::Command,
                    "video-display",
                    t!("Show %{name}'s screen", name),
                    &[command(&json!({"op": "screen", "machine": name}))],
                )
                .detail(t!("Virtual machine"))
                .keywords(format!("machine vm display console viewer {label}")),
            );
        }
        out.push(
            Entry::new(
                Category::Command,
                "system-shutdown",
                t!("Shut down %{name}", name),
                &[command(&json!({"op": "shut_down", "machine": name}))],
            )
            .detail(t!("Virtual machine"))
            .keywords(format!("machine vm stop power off {label}")),
        );
    }
    out
}

/// A service machine's apps when the machines are not shown: plain names,
/// which start the machine behind them when it is off.
fn hidden_apps(machine: &Value, name: &str) -> Vec<Entry> {
    let none = Vec::new();
    machine["apps"]
        .as_array()
        .unwrap_or(&none)
        .iter()
        .filter_map(|app| {
            let (id, app_name) = (text(app, "id"), text(app, "name"));
            (!id.is_empty() && !app_name.is_empty()).then(|| {
                Entry::new(
                    Category::App,
                    "computer",
                    app_name.to_owned(),
                    &[command(&json!({"op": "open", "machine": name, "app": id}))],
                )
                .detail(t!("Runs apart from your other apps"))
                .keywords(id.to_owned())
            })
        })
        .collect()
}
