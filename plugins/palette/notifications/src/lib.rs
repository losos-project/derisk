//! Notifications: the ones that came in and were neither opened nor
//! dismissed, newest first, under the heading "Notification centre".
//!
//! The session publishes them as the `notifications` source while the
//! palette is open, which only the shell itself may register, and carries
//! out what is picked:
//!
//! ```text
//! {"notifications":[{"id":7,"title":"Lunch?","detail":"12:04 · Mail · At noon"}]}
//! {"op":"open","id":7}
//! {"op":"dismiss_all"}
//! ```

use derisk_palette_sdk::{
    Category, Entry, Guest, Hook, Input, Manifest, Value, View, export, json, serde_json, t,
};

/// The registration this plugin reads.
const SOURCE: &str = "notifications";

struct Notifications;

impl Guest for Notifications {
    fn describe() -> Manifest {
        Manifest::new("notifications", "The notifications that came in")
            .hooks(&[Hook::Entries])
            .inputs(&[Input::Registered])
            .sources(&[SOURCE])
            .categories(&[Category::Notification, Category::Command])
            .actions(&["palette_command"])
    }

    fn entries(view: View) -> Vec<Entry> {
        entries(&view)
    }

    fn query(_view: View, _text: String) -> Vec<Entry> {
        Vec::new()
    }
}

/// The catalog: one row per notification and one that dismisses them all, or
/// one that says there are none.
#[must_use]
pub fn entries(view: &View) -> Vec<Entry> {
    let registration = view.registered.iter().find(|r| r.source == SOURCE);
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
        let open = command(&json!({"op": "open", "id": n["id"].as_u64()?}));
        Some(row(n["title"].as_str()?, &[open]).detail(n["detail"].as_str().unwrap_or_default()))
    });
    let all = Entry::new(
        Category::Command,
        "edit-clear-all",
        t!("Dismiss All Notifications"),
        &[command(&json!({"op": "dismiss_all"}))],
    );
    rows.chain([all.keywords("clear notification centre center")])
        .collect()
}

fn command(command: &Value) -> Value {
    json!({"action": "palette_command", "source": SOURCE, "command": command})
}

export!(Notifications with_types_in derisk_palette_sdk::bindings);

#[cfg(test)]
mod tests {
    use derisk_palette_sdk::Registration;

    use super::*;

    fn rows(data: &Value) -> Vec<Entry> {
        entries(&View {
            registered: vec![Registration {
                source: SOURCE.into(),
                data: data.to_string(),
            }],
            ..View::default()
        })
    }

    #[test]
    fn each_is_a_row_and_one_more_dismisses_them() {
        let rows = rows(&json!({"notifications": [
            {"id": 7, "title": "Lunch?", "detail": "12:04 · Mail"},
            {"id": 3, "title": "Saved", "detail": "11:58 · derisk"},
        ]}));
        let titles: Vec<_> = rows.iter().map(|row| row.title.as_str()).collect();
        assert_eq!(titles, ["Lunch?", "Saved", "Dismiss All Notifications"]);
        assert_eq!(rows[0].category, Category::Notification);
        assert_eq!(rows[0].detail, "12:04 · Mail");
        assert_eq!(
            rows[0].parsed_actions(),
            [command(&json!({"op": "open", "id": 7}))]
        );
        assert_eq!(rows[2].category, Category::Command);
    }

    #[test]
    fn none_is_said_and_nothing_registered_is_not() {
        let none = rows(&json!({"notifications": []}));
        assert_eq!(none.len(), 1);
        assert_eq!(none[0].actions.len(), 0);
        assert_eq!(entries(&View::default()).len(), 0);
        assert_eq!(rows(&json!("not notifications")).len(), 0);
    }
}
