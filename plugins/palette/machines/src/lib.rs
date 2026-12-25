//! Virtual machines: "Start work", "Shut down work", each app a machine
//! has, as "Foot in work", and "Show work's screen" for a running machine
//! with a screen of its own.
//!
//! The session publishes its machines as the `machines` source, which only
//! the shell itself may register (an agent connection cannot speak for it),
//! and carries out what is picked:
//!
//! ```text
//! {"show":true,"machines":[{"name":"work","label":"blue","running":true,"screen":false,
//!   "service":false,"apps":[{"id":"foot","name":"Foot"}]}]}
//! {"op":"open","machine":"work","app":"foot"}
//! {"op":"start","machine":"work"}
//! {"op":"shut_down","machine":"work"}
//! {"op":"screen","machine":"work"}
//! ```
//!
//! A machine's apps are what its guest agent listed the last time the
//! session asked, kept while the machine is off, or until then what its
//! template ships; picking one of a machine that is off starts it. A
//! machine nothing is known of yet has none.
//!
//! A `service` machine is the OS's own, such as the Flatpak machine: its
//! apps are offered, and starting it is left to them, but it is not
//! offered to start, shut down or show.
//!
//! `show` is whether the person asked to see the machines (Settings'
//! `machines.show`). When it is false the machines are not mentioned at
//! all: no starting, shutting down or screens, no machine's name on a row,
//! and only the OS's own machines' apps, each under its own name. People
//! who want apps kept apart get that without having to know how.

mod catalog;

pub use catalog::entries;
use derisk_palette_sdk::{
    Category, Entry, Guest, Hook, Input, Manifest, Value, View, export, json,
};

/// The registration this plugin reads.
const SOURCE: &str = "machines";

struct Machines;

impl Guest for Machines {
    fn describe() -> Manifest {
        Manifest::new("machines", "Virtual machines and the apps in them")
            .hooks(&[Hook::Entries])
            .inputs(&[Input::Registered])
            .sources(&[SOURCE])
            .categories(&[Category::App, Category::Command])
            .actions(&["palette_command"])
    }

    fn entries(view: View) -> Vec<Entry> {
        entries(&view)
    }

    fn query(_view: View, _text: String) -> Vec<Entry> {
        Vec::new()
    }
}

fn command(command: &Value) -> Value {
    json!({"action": "palette_command", "source": SOURCE, "command": command})
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

export!(Machines with_types_in derisk_palette_sdk::bindings);

#[cfg(test)]
mod tests {
    use derisk_palette_sdk::Registration;

    use super::*;

    fn view(data: &Value) -> View {
        View {
            registered: vec![Registration {
                source: SOURCE.into(),
                data: data.to_string(),
            }],
            ..View::default()
        }
    }

    #[test]
    fn a_running_machine_offers_its_apps_and_a_stopped_one_starting() {
        let rows = entries(&view(&json!({"machines": [
            {"name": "work", "label": "blue", "running": true,
             "apps": [{"id": "foot", "name": "Foot"}, {"id": "", "name": "Nameless"}]},
            {"name": "web", "label": "red", "running": false, "apps": []},
        ]})));
        let titles: Vec<_> = rows.iter().map(|e| e.title.as_str()).collect();
        assert_eq!(titles, ["Foot in work", "Shut down work", "Start web"]);
        assert_eq!(
            rows[0].parsed_actions(),
            [json!({"action": "palette_command", "source": "machines",
                    "command": {"op": "open", "machine": "work", "app": "foot"}})]
        );
        assert_eq!(rows[0].category, Category::App);
        assert!(rows[2].keywords.contains("red"));
    }

    #[test]
    fn hidden_machines_offer_only_the_os_machines_apps_by_name() {
        let rows = entries(&view(&json!({"show": false, "machines": [
            {"name": "work", "label": "blue", "running": true,
             "apps": [{"id": "foot", "name": "Foot"}]},
            {"name": "flatpak", "label": "purple", "running": false, "service": true,
             "apps": [{"id": "io.github.kolunmi.Bazaar", "name": "Bazaar"}]},
        ]})));
        let titles: Vec<_> = rows.iter().map(|e| e.title.as_str()).collect();
        assert_eq!(titles, ["Bazaar"]);
        assert_eq!(
            rows[0].parsed_actions(),
            [json!({"action": "palette_command", "source": "machines",
                    "command": {"op": "open", "machine": "flatpak",
                                "app": "io.github.kolunmi.Bazaar"}})]
        );
        assert!(!rows[0].detail.contains("flatpak"));
    }

    #[test]
    fn a_stopped_machine_offers_the_apps_it_had_and_starts_for_them() {
        let rows = entries(&view(&json!({"machines": [
            {"name": "flatpak", "label": "purple", "running": false,
             "apps": [{"id": "io.github.kolunmi.Bazaar", "name": "Bazaar"}]},
        ]})));
        let titles: Vec<_> = rows.iter().map(|e| e.title.as_str()).collect();
        assert_eq!(titles, ["Start flatpak", "Bazaar in flatpak"]);
        assert_eq!(
            rows[1].parsed_actions(),
            [json!({"action": "palette_command", "source": "machines",
                    "command": {"op": "open", "machine": "flatpak",
                                "app": "io.github.kolunmi.Bazaar"}})]
        );
        assert_eq!(rows[1].detail, "Starts the flatpak machine and opens there");
    }

    #[test]
    fn a_running_machine_with_a_screen_offers_showing_it() {
        let rows = entries(&view(&json!({"machines": [
            {"name": "win", "label": "purple", "running": true, "screen": true, "apps": []},
            {"name": "off", "label": "green", "running": false, "screen": true, "apps": []},
        ]})));
        let titles: Vec<_> = rows.iter().map(|e| e.title.as_str()).collect();
        assert_eq!(titles, ["Show win's screen", "Shut down win", "Start off"]);
        assert_eq!(
            rows[0].parsed_actions(),
            [json!({"action": "palette_command", "source": "machines",
                    "command": {"op": "screen", "machine": "win"}})]
        );
    }

    #[test]
    fn a_service_machine_offers_only_its_apps() {
        for running in [false, true] {
            let rows = entries(&view(&json!({"machines": [
                {"name": "flatpak", "label": "black", "running": running,
                 "screen": true, "service": true,
                 "apps": [{"id": "org.gnome.Maps", "name": "Maps"}]},
            ]})));
            let titles: Vec<_> = rows.iter().map(|e| e.title.as_str()).collect();
            assert_eq!(titles, ["Maps in flatpak"]);
        }
    }

    #[test]
    fn nothing_without_the_shells_registration() {
        assert!(entries(&View::default()).is_empty());
        assert!(entries(&view(&json!("not machines"))).is_empty());
    }
}
