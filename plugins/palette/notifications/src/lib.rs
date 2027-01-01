//! Notifications: the ones that came in and were neither opened nor
//! dismissed, newest first, under the heading "Notification centre". The
//! session publishes them as the `notifications` source while the palette is
//! open, which only the shell itself may register, and carries out what is
//! picked: `{"op":"open","id":7}` or `{"op":"dismiss_all"}`.

#![no_std]

extern crate alloc;

use alloc::{string::String, vec, vec::Vec};

use derisk_palette_sdk::{
    Category, Entry, Guest, Hook, Input, Manifest, Value, View, export, json, serde_json, t,
};

struct Notifications;

impl Guest for Notifications {
    fn describe() -> Manifest {
        Manifest::new("notifications", "The notifications that came in")
            .hooks(&[Hook::Entries])
            .inputs(&[Input::Registered])
            .sources(&[Self::source()])
            .categories(&[Category::Notification, Category::Command])
            .actions(&["palette_command"])
    }

    fn entries(view: View) -> Vec<Entry> {
        Self::rows(&view)
    }

    fn query(_view: View, _text: String) -> Vec<Entry> {
        Vec::new()
    }
}

impl Notifications {
    /// The registration this plugin reads.
    fn source() -> &'static str {
        "notifications"
    }

    /// The catalog: one row per notification and one that dismisses them all, or
    /// one that says there are none.
    fn rows(view: &View) -> Vec<Entry> {
        let registration = view.registered.iter().find(|r| r.source == Self::source());
        let data = registration.and_then(|r| serde_json::from_str::<Value>(&r.data).ok());
        let list = data.and_then(|mut data| Some(data.get_mut("notifications")?.take()));
        let Some(Value::Array(list)) = list else {
            return Vec::new();
        };
        let row = |title: &str, commands: &[Value]| {
            let icon = "preferences-system-notifications";
            Entry::new(Category::Notification, icon, title, commands)
                .keywords("notification notifications centre center")
        };
        if list.is_empty() {
            return vec![row(&t!("No notifications"), &[])];
        }
        let rows = list.iter().filter_map(|n| {
            let open = Self::command(&json!({"op": "open", "id": n["id"].as_u64()?}));
            Some(
                row(n["title"].as_str()?, &[open]).detail(n["detail"].as_str().unwrap_or_default()),
            )
        });
        let all = Entry::new(
            Category::Command,
            "edit-clear-all",
            t!("Dismiss All Notifications"),
            &[Self::command(&json!({"op": "dismiss_all"}))],
        );
        rows.chain([all.keywords("clear notification centre center")])
            .collect()
    }

    /// What the session is asked to do.
    fn command(command: &Value) -> Value {
        json!({"action": "palette_command", "source": Self::source(), "command": command})
    }
}

export!(Notifications with_types_in derisk_palette_sdk::bindings);

#[cfg(test)]
mod tests;
