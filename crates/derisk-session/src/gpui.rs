//! Starting the core apps, each a `derisk-gpui` window.

use std::env;

use tracing::warn;

use super::Session;
use derisk_apps::COMPATIBILITY;
use derisk_desktop::packed::Packed;
use derisk_dm::greeter::bare;
use derisk_guests::Guest;

impl Session {
    /// The command that opens the core app `id` with `arguments`: a file, a
    /// folder or a page's name. Its Flatpak if there is one, else the
    /// image's `derisk-gpui`. Empty when that is not beside this executable.
    pub(super) fn core_argv(id: &str, arguments: &[String]) -> Vec<String> {
        let Some(gpui) = bare::gpui_beside() else {
            warn!("cannot open {id}: derisk-gpui is not installed beside derisk");
            return Vec::new();
        };
        let program = [gpui.to_string_lossy().into_owned(), id.to_owned()];
        Self::packed_argv(id, &program, arguments)
    }

    /// The command that opens derisk's app `id` with `arguments`: its
    /// Flatpak, which opens the image's `program` if it is broken, or that
    /// program when there is no Flatpak that can do the same.
    pub(super) fn packed_argv(id: &str, program: &[String], arguments: &[String]) -> Vec<String> {
        if let (Some(packed), Ok(derisk)) = (Packed::find(id, arguments), env::current_exe()) {
            return packed.command(&derisk, program, arguments);
        }
        [program, arguments].concat()
    }

    /// The command of the desktop file `app`. For derisk's terminal and Agent
    /// it opens their Flatpak, unless the file is already the Flatpak's.
    pub(super) fn entry_argv(app: &str, argv: Vec<String>) -> Vec<String> {
        let id = app.strip_suffix(".desktop").unwrap_or(app);
        match argv.split_first() {
            Some((program, arguments)) if !program.ends_with("/flatpak") => {
                Self::packed_argv(id, &argv[..1], arguments)
            }
            _ => argv,
        }
    }

    /// The command that opens `system`'s page in Compatibility.
    pub(super) fn system_argv(system: Guest) -> Vec<String> {
        Self::core_argv(COMPATIBILITY, &[system.key().to_owned()])
    }

    /// Opens Compatibility on the page of the system called `name`, or says
    /// that none is. Each had an app of its own once, which scripts and
    /// shortcuts may still name.
    pub(super) fn open_system(&mut self, name: &str) -> bool {
        let system = Guest::called(name);
        if let Some(system) = system {
            self.open_core(COMPATIBILITY, &[system.key().to_owned()]);
        }
        system.is_some()
    }

    /// Opens the core app `id` with `arguments` (see [`Session::core_argv`]).
    pub(super) fn open_core(&mut self, id: &str, arguments: &[String]) {
        let argv = Self::core_argv(id, arguments);
        if !argv.is_empty() {
            self.spawn_command(id, &argv);
        }
    }
}
