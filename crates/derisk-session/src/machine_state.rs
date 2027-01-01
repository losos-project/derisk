//! What the shell shows of virtual machines, read each second.

use std::time::Instant;

use derisk_branding::Branding;
use derisk_machines::Phase;
use derisk_shell::notification_stack::Incoming;
use derisk_shell::{bar::Machines, shell::WindowMachine};
use tracing::debug;

use super::{SHELL, Session};
use derisk_services::machines;

impl Session {
    pub(super) fn tick_machines(&mut self) {
        if let Some(machines) = &mut self.machines {
            machines.poll(&mut self.commands);
            for name in self.shell.machines_with_windows() {
                if let Some(machine) = machines.machine(&name) {
                    self.shell.relabel_machine(&name, machine.label);
                }
            }
            // The machines themselves are shown only when the person asked
            // for them. A machine's windows keep their label's frame
            // either way, and its apps stay in the palette.
            let show = self.settings.current().machines.show;
            self.shell.machines = Machines {
                on: machines
                    .running()
                    .filter(|_| show)
                    .map(|m| {
                        let machine = WindowMachine {
                            name: m.name.clone(),
                            label: m.label,
                        };
                        (machine, m.phase() == Phase::Starting)
                    })
                    .collect(),
                opening: machines.opening(),
            };
            for failure in machines.take_failures() {
                let failed = Incoming {
                    app_name: Branding::system().name().into(),
                    summary: failure.summary,
                    body: failure.why,
                    expire_timeout: -1,
                    ..Incoming::default()
                };
                self.notifications.notify(failed, Instant::now());
            }
            // Machines nobody can see are stopped once their apps are gone;
            // a person who manages them stops them as they like.
            if show {
                machines.keep_all();
            } else {
                machines.tidy(&self.shell.machines_with_windows());
            }
            // Registered again each tick; the palette and the overview ask
            // their plugins again only when what they read has changed.
            let card = match show.then(|| machines.card()).flatten() {
                Some(card) => self.shell.widgets.register(card, Some(SHELL)),
                None => self.shell.widgets.remove(machines::SOURCE, Some(SHELL)),
            };
            let apps = if machines.any() {
                self.shell.palette_sources.register(
                    machines::SOURCE.into(),
                    machines.palette(show),
                    Some(SHELL),
                )
            } else {
                self.shell
                    .palette_sources
                    .remove(machines::SOURCE, Some(SHELL))
            };
            if let Err(e) = card.and(apps) {
                debug!(error = e, "machines are not in the palette and overview");
            }
            self.group_machines();
        }
    }

    /// Has the palette list the rows of each machine the person made as one,
    /// while they are shown at all: else its apps go by their names alone,
    /// and a group would give the machine away.
    pub(super) fn group_machines(&mut self) {
        let show = self.settings.current().machines.show;
        let machines = self.machines.iter().filter(|_| show);
        let names = machines.flat_map(|machines| machines.people().map(|m| m.name.as_str()));
        self.ui.palette.groups.set_machines(names);
    }
}
