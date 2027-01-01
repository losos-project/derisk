//! What the palette and the overview show of the machines.

use derisk_words::t;
use std::{collections::HashMap, fmt::Write};

use derisk_machines::{GuestApp, Machine, Phase};
use derisk_shell::widgets::{CustomWidget, MAX_ROWS, WidgetRow};
use serde_json::{Value, json};

use super::{MANAGE, MachineDisplays, SOURCE};

impl MachineDisplays {
    /// The machines as the palette's `machines` plugin reads them: each
    /// one's name, label and whether it runs, and the apps it has. The
    /// OS's service machines are there for their apps, such as the
    /// Flatpak machine's, marked so the plugin offers nothing else of them.
    ///
    /// `show` is whether the person asked to see the machines
    /// (`machines.show`): when not, the plugin offers the apps of the OS's
    /// own machines under their own names and nothing about the machines.
    #[must_use]
    pub fn palette(&self, show: bool) -> Value {
        palette(&self.machines, &self.apps, show)
    }

    /// The overview's card: how many machines run, a button starting or
    /// shutting down each, and one opening the Machines app. `None` when
    /// there are no machines, so the overview has no empty card.
    #[must_use]
    pub fn card(&self) -> Option<CustomWidget> {
        card(&self.people().cloned().collect::<Vec<_>>())
    }

    /// The machines a person has, which the overview and the top bar show:
    /// not the OS's service machines, such as the Tor gateway, whose
    /// windows (if any) are still framed through [`Self::machine`].
    pub fn people(&self) -> impl Iterator<Item = &Machine> {
        self.machines.iter().filter(|m| !m.service)
    }
}

/// What [`MachineDisplays::palette`] says of `machines` and their `apps`.
fn palette(machines: &[Machine], apps: &HashMap<String, Vec<GuestApp>>, show: bool) -> Value {
    let machines: Vec<Value> = machines
        .iter()
        .map(|m| {
            let apps: Vec<Value> = apps
                .get(&m.name)
                .into_iter()
                .flatten()
                .map(|a| json!({"id": a.id, "name": a.name}))
                .collect();
            json!({
                "name": m.name,
                "label": m.label.name(),
                "running": m.state.is_active(),
                "screen": m.screen,
                "service": m.service,
                "apps": apps,
            })
        })
        .collect();
    json!({ "show": show, "machines": machines })
}

/// [`MachineDisplays::card`] for `machines`.
fn card(machines: &[Machine]) -> Option<CustomWidget> {
    if machines.is_empty() {
        return None;
    }
    let running = machines.iter().filter(|m| m.state.is_active()).count();
    let mut text = t!(
        "%{running} of %{count} running",
        running,
        count = machines.len()
    );
    for m in machines.iter().filter(|m| m.phase() == Phase::Starting) {
        // Writing to a String cannot fail.
        let _ = write!(text, "{}", t!(", %{name} is starting", name = m.name));
    }
    let mut rows = vec![WidgetRow::Text { text, dim: true }];
    // A button each, as many as fit beside the count and the Machines
    // button; the app lists every one.
    for m in machines.iter().take(MAX_ROWS - 2) {
        let (label, op) = if m.state.is_active() {
            (t!("Shut down %{name}", name = m.name), "shut_down")
        } else {
            (t!("Start %{name}", name = m.name), "start")
        };
        rows.push(WidgetRow::Button {
            label,
            item: format!("{op}:{}", m.name),
        });
    }
    rows.push(WidgetRow::Button {
        label: t!("Machines…").into(),
        item: MANAGE.into(),
    });
    Some(CustomWidget {
        id: SOURCE.into(),
        title: t!("Machines").into(),
        icon: Some("computer".into()),
        rows,
    })
}

#[cfg(test)]
mod tests {
    use derisk_machines::{Label, State};

    use super::*;

    fn machine(name: &str, label: Label, state: State) -> Machine {
        Machine {
            name: name.into(),
            uuid: String::new(),
            label,
            state,
            ..Machine::default()
        }
    }

    #[test]
    fn the_palette_hears_of_machines_apps_running_or_not() {
        let machines = [
            machine("work", Label::Blue, State::Running),
            machine("flatpak", Label::Purple, State::Off),
            machine("web", Label::Red, State::Off),
        ];
        let apps = HashMap::from([
            (
                "work".to_owned(),
                vec![GuestApp {
                    id: "foot".into(),
                    name: "Foot".into(),
                }],
            ),
            (
                "flatpak".to_owned(),
                vec![GuestApp {
                    id: "io.github.kolunmi.Bazaar".into(),
                    name: "Bazaar".into(),
                }],
            ),
        ]);
        assert_eq!(
            palette(&machines, &apps, true),
            json!({"show": true, "machines": [
                {"name": "work", "label": "blue", "running": true, "screen": false, "service": false,
                 "apps": [{"id": "foot", "name": "Foot"}]},
                {"name": "flatpak", "label": "purple", "running": false, "screen": false, "service": false,
                 "apps": [{"id": "io.github.kolunmi.Bazaar", "name": "Bazaar"}]},
                {"name": "web", "label": "red", "running": false, "screen": false, "service": false,
                 "apps": []},
            ]})
        );
    }

    #[test]
    fn the_card_starts_and_shuts_down_and_fits_the_overview() {
        assert_eq!(card(&[]), None);
        let card = card(&[
            machine("work", Label::Blue, State::Running),
            machine("web", Label::Red, State::Off),
        ])
        .unwrap();
        card.check().unwrap();
        let items: Vec<_> = card
            .rows
            .iter()
            .map(|r| match r {
                WidgetRow::Text { text, .. } => text.clone(),
                WidgetRow::Button { label, item } => format!("{label} [{item}]"),
                WidgetRow::Progress { .. } => String::new(),
            })
            .collect();
        assert_eq!(
            items,
            [
                "1 of 2 running",
                "Shut down work [shut_down:work]",
                "Start web [start:web]",
                "Machines… [manage]",
            ]
        );
        let many: Vec<Machine> = (0..20)
            .map(|i| machine(&format!("m{i}"), Label::Gray, State::Off))
            .collect();
        super::card(&many).unwrap().check().unwrap();
    }
}
