//! Opening apps, their actions and files.

use std::path::{Path, PathBuf};

use derisk_actions::systemd;
use derisk_apps::COMPATIBILITY;
use derisk_desktop::host::Host;
use derisk_guests::Guest;
use mcsapi_compositor::Command;
use tracing::{info, warn};

use super::session::Session;
use derisk_services::machines;

impl Session {
    pub(super) fn session_started(&mut self, wayland_display: &str) {
        wayland_display.clone_into(&mut self.wayland_display);
        if self.execute {
            for argv in systemd::session_start_argv(wayland_display) {
                let _ = systemd::run(&argv);
            }
        }
        info!("derisk session on WAYLAND_DISPLAY={wayland_display}");
        systemd::notify_ready("derisk session running");
    }

    /// Opens `app`: a core app in a `derisk-gpui` window, anything else
    /// through the compositor.
    pub(super) fn launch(&mut self, app: &str) {
        let id = derisk_apps::named(app).map(|core| core.id);
        // Hidden machines mean no way to the Machines app: not by shortcut,
        // not by the palette, not by the top bar.
        if id == Some(derisk_apps::MACHINES) && !self.settings.current().machines.show {
            warn!("the Machines app is hidden; Settings shows it");
            return;
        }
        if let Some(id) = id {
            self.open_core(id, &[]);
            return;
        }
        if self.open_system(app) {
            return;
        }
        // Settings may send apps to a machine. Not derisk's own, which only
        // this compositor can draw; and here after all when that machine
        // is gone, rather than nowhere.
        let machine = &self.settings.current().machines.open_apps_in;
        if !machine.is_empty()
            && let Some(machines) = &mut self.machines
            && machines.open(machine, app)
        {
            return;
        }
        if !self.show_ready(app) {
            self.commands.push(Command::Launch(app.to_owned()));
        }
    }

    /// Runs an app's desktop action: a core app's opens its page or folder,
    /// an installed app's runs its `Exec`.
    pub(super) fn launch_action(&mut self, app: &str, id: &str) {
        if let Some(core) = derisk_apps::find(app) {
            let home = std::env::var_os("HOME").map_or_else(|| "/".into(), PathBuf::from);
            let args = derisk_gpui::Program::from_id(core.id)
                .and_then(|program| program.action_args(id, &home));
            if let Some(args) = args {
                self.open_core(core.id, &args);
            } else {
                info!("{} has no action {id:?}", core.id);
            }
            return;
        }
        if self.open_system(app) {
            return;
        }
        let Some(argv) = self.installed_entry(app).and_then(|e| e.action_argv(id)) else {
            info!("{app} has no action {id:?}");
            return;
        };
        let argv = Self::entry_argv(app, argv);
        self.spawn_command(app, &Host::current().command(argv));
    }

    /// Opens `path` in a core app, as `xdg-open` asks through the app's
    /// desktop file. Only derisk's own apps are drawn here, so another
    /// app's ID opens nothing.
    pub(super) fn open_in(&mut self, app: &str, path: &Path) {
        let Some(core) = derisk_apps::find(app) else {
            info!("{app} is not a core app, so it opens no file here");
            return;
        };
        if derisk_gpui::Program::from_id(core.id).is_some_and(derisk_gpui::Program::opens_files) {
            self.open_core(core.id, &[path.to_string_lossy().into_owned()]);
        } else {
            info!("{} opens no files", core.id);
        }
    }

    /// A press on the overview's machines card: open the Machines app, or
    /// start or shut down the machine the button names (`start:work`).
    pub(super) fn machines_pressed(&mut self, item: &str) {
        if item == machines::MANAGE {
            self.launch(derisk_machines::APP_ID);
            return;
        }
        let acted = item.split_once(':').is_some_and(|(op, machine)| {
            self.machines
                .as_mut()
                .is_some_and(|m| m.act(op, machine, None))
        });
        if !acted {
            warn!(item, "no such machine or command");
        }
    }

    /// Runs `argv` for `app`: as a transient unit with `--execute`,
    /// otherwise as a child with this session's `WAYLAND_DISPLAY`.
    pub(super) fn spawn_command(&mut self, app: &str, argv: &[String]) {
        let argv = self.drawing(app, argv.to_vec());
        self.launches += 1;
        if self.execute {
            let instance = systemd::instance(self.launches);
            if let Some(mut unit) = systemd::launch_command_argv(app, instance, &argv) {
                let split = unit.iter().position(|a| a == "--").unwrap_or(unit.len());
                unit.insert(
                    split,
                    format!("--setenv=WAYLAND_DISPLAY={}", self.wayland_display),
                );
                for (key, value) in &self.theme_env {
                    unit.insert(split, format!("--setenv={key}={value}"));
                }
                // Said in the journal, where the unit's own lines are, so a
                // launch that came to nothing is not a silent one.
                match systemd::run(&unit) {
                    Ok(out) if out.status.success() => {}
                    Ok(out) => warn!(
                        app,
                        "cannot launch: {}",
                        String::from_utf8_lossy(&out.stderr).trim()
                    ),
                    Err(e) => warn!(app, "cannot run systemd-run: {e}"),
                }
            }
        } else if let Some((program, args)) = argv.split_first()
            && let Err(e) = std::process::Command::new(program)
                .args(args)
                .env("WAYLAND_DISPLAY", &self.wayland_display)
                .envs(self.theme_env.iter().map(|(k, v)| (k, v)))
                .spawn()
        {
            warn!("{program}: {e}");
        }
    }

    pub(super) fn spawn_argv(&mut self, app: &str) -> Vec<String> {
        if let Some(core) = derisk_apps::named(app) {
            return self.drawing(core.id, Self::core_argv(core.id, &[]));
        }
        if let Some(system) = Guest::called(app) {
            return self.drawing(COMPATIBILITY, Self::system_argv(system));
        }
        if !systemd::is_launchable(app) {
            warn!("refusing to launch {app:?}");
            return Vec::new();
        }
        // An installed app's desktop file ID runs its `Exec`; any other name
        // runs as a plain command.
        let command = match self.installed_entry(app) {
            Some(entry) => Self::entry_argv(app, entry.argv()),
            None => vec![app.strip_suffix(".desktop").unwrap_or(app).to_owned()],
        };
        if command.is_empty() {
            warn!("invalid Exec for {app:?}");
            return Vec::new();
        }
        let command = self.drawing(app, command);
        self.launches += 1;
        if self.execute
            && let Some(mut argv) =
                systemd::launch_command_argv(app, systemd::instance(self.launches), &command)
        {
            // systemd-run takes its options before the `--` and the command.
            let split = argv.iter().position(|a| a == "--").unwrap_or(argv.len());
            argv.insert(
                split,
                format!("--setenv=WAYLAND_DISPLAY={}", self.wayland_display),
            );
            return argv;
        }
        Host::current().command(command)
    }
}
