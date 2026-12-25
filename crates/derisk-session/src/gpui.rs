//! Starting the core apps, each a `derisk-gpui` window.

use tracing::warn;

use super::Session;
use derisk_dm::greeter::bare;

impl Session {
    /// The command that opens the core app `id` with `args`: a file, a
    /// folder or a page's name. Empty when `derisk-gpui`, which draws the
    /// apps, is not installed beside this executable.
    pub(super) fn core_argv(id: &str, args: &[String]) -> Vec<String> {
        let Some(gpui) = bare::gpui_beside() else {
            warn!("cannot open {id}: derisk-gpui is not installed beside derisk");
            return Vec::new();
        };
        let mut argv = vec![gpui.to_string_lossy().into_owned(), id.to_owned()];
        argv.extend_from_slice(args);
        argv
    }

    /// Opens the core app `id` with `args` (see [`Session::core_argv`]).
    pub(super) fn open_core(&mut self, id: &str, args: &[String]) {
        let argv = Self::core_argv(id, args);
        if !argv.is_empty() {
            self.spawn_command(id, &argv);
        }
    }
}
