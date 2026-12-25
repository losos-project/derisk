//! Keeping each machine's sockets and waypipe client in step with what
//! libvirt and the ordering thread say.

use std::{process::Stdio, time::Instant};

use derisk_machines::{Machine, display};
use mcsapi_compositor::{Command, Sandbox};
use tracing::{info, warn};

use super::{MachineDisplays, opening::Heard};

impl MachineDisplays {
    /// Takes the latest list from libvirt and opens or closes each
    /// machine's sockets to match, queueing what the compositor has to do.
    pub fn poll(&mut self, commands: &mut Vec<Command>) {
        if let Some(latest) = self.changes.try_iter().last() {
            self.machines = latest;
            self.recall_apps();
        }
        let heard: Vec<Heard> = self.heard.try_iter().collect();
        for heard in heard {
            self.hear(heard);
        }
        self.ask_for_apps();
        // A waypipe client that died (killed, or crashed on a bad stream)
        // is started again below, while its machine runs.
        self.clients.retain(|name, child| match child.try_wait() {
            Ok(None) => true,
            Ok(Some(status)) => {
                warn!(machine = name, %status, "waypipe client exited");
                false
            }
            Err(_) => false,
        });
        // Before the loop below opens new machines' sockets: a machine's
        // screen is shown on its socket, so it waits for the poll after the
        // compositor has made it.
        self.show_screens();
        let wanted: Vec<&Machine> = self
            .machines
            .iter()
            .filter(|m| m.state.is_active() && display::has_display(m))
            .collect();
        let gone: Vec<String> = self
            .clients
            .keys()
            .filter(|name| wanted.iter().all(|m| &m.name != *name))
            .cloned()
            .collect();
        self.failed
            .retain(|name| wanted.iter().any(|m| &m.name == name));
        for name in gone {
            if let Some(mut child) = self.clients.remove(&name) {
                let _ = child.kill();
                let _ = child.wait();
            }
            let _ = std::fs::remove_file(self.sockets.waypipe(&name));
            commands.push(Command::CloseSandbox(self.sockets.wayland(&name)));
            // Its viewer waits for it to start again (`--reconnect`), but
            // shows nothing meanwhile; and a screen hidden while it ran is
            // shown when it starts again.
            if let Some(mut child) = self.viewers.remove(&name) {
                let _ = child.kill();
                let _ = child.wait();
            }
            self.hidden.remove(&name);
            self.shown.remove(&name);
            info!(
                machine = name,
                "machine stopped; its windows' socket is closed"
            );
        }
        for machine in wanted {
            if self.clients.contains_key(&machine.name) || self.failed.contains(&machine.name) {
                continue;
            }
            let [engine, app_id, instance_id] = display::sandbox(machine);
            commands.push(Command::Sandbox {
                socket: self.sockets.wayland(&machine.name),
                sandbox: Sandbox {
                    engine: Some(engine),
                    app_id: Some(app_id),
                    instance_id: Some(instance_id),
                },
            });
            // A socket left by a client of an earlier session would make
            // this one's fail to listen.
            let _ = std::fs::remove_file(self.sockets.waypipe(&machine.name));
            match self
                .sockets
                .waypipe_client(&machine.name)
                .stdin(Stdio::null())
                .spawn()
            {
                Ok(child) => {
                    info!(
                        machine = machine.name,
                        "machine runs; its windows can come in"
                    );
                    self.clients.insert(machine.name.clone(), child);
                }
                Err(e) => {
                    warn!(machine = machine.name, error = %e, "cannot start waypipe");
                    self.failed.insert(machine.name.clone());
                    commands.push(Command::CloseSandbox(self.sockets.wayland(&machine.name)));
                }
            }
        }
    }

    pub(super) fn hear(&mut self, heard: Heard) {
        match heard {
            Heard::Apps(machine, apps) => {
                self.answered.insert(machine.clone(), Instant::now());
                if let Some(found) = self.machine(&machine) {
                    self.keep_apps(&found.uuid, &apps);
                }
                self.apps.insert(machine, apps);
            }
            Heard::Opened { machine, app } => {
                self.openings.over(&machine, &app, None, Instant::now());
            }
            Heard::Failed { machine, app, why } => {
                self.openings
                    .over(&machine, &app, Some(why), Instant::now());
            }
            Heard::Refused(failure) => self.openings.refused(failure),
            Heard::Show(machine) => self.show(machine),
        }
    }
}

impl Drop for MachineDisplays {
    fn drop(&mut self) {
        for (_, mut child) in self.viewers.drain() {
            let _ = child.kill();
            let _ = child.wait();
        }
        for (name, mut child) in self.clients.drain() {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_file(self.sockets.waypipe(&name));
        }
    }
}
