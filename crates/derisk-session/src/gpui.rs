//! Starting the core apps, each a `derisk-gpui` window.

use std::env;

use tracing::warn;

use super::Session;
use derisk_desktop::packed::Packed;
use derisk_dm::greeter::bare;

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

    /// Opens the core app `id` with `arguments` (see [`Session::core_argv`]).
    pub(super) fn open_core(&mut self, id: &str, arguments: &[String]) {
        let argv = Self::core_argv(id, arguments);
        if !argv.is_empty() {
            self.spawn_command(id, &argv);
        }
    }
}
