//! Starting the core apps that are ported to GPUI as `derisk-gpui` windows.

use std::path::Path;

use super::Session;

impl Session {
    /// Opens `id` as a `derisk-gpui` window, on `path` when given, and says
    /// whether it did. It does not when `derisk-gpui` is not installed or the
    /// app is not ported (or takes no path), so the caller falls back to the
    /// in-process app.
    pub(super) fn spawn_gpui(&mut self, id: &str, path: Option<&Path>) -> bool {
        let Some(gpui) = self.gpui.clone() else {
            return false;
        };
        let ported = derisk_gpui::Program::from_id(id)
            .is_some_and(|program| path.is_none() || program.opens_files());
        if !ported {
            return false;
        }
        let mut argv = vec![gpui.to_string_lossy().into_owned(), id.to_owned()];
        argv.extend(path.map(|path| path.to_string_lossy().into_owned()));
        self.spawn_command(id, &argv);
        true
    }

    /// Opens `id`'s desktop action `action` as a `derisk-gpui` window, when
    /// it is a page of the app (Android's Apps) rather than another window,
    /// and says whether it did.
    pub(super) fn spawn_gpui_action(&mut self, id: &str, action: &str) -> bool {
        let Some(gpui) = self.gpui.clone() else {
            return false;
        };
        if !derisk_gpui::Program::from_id(id).is_some_and(|program| program.has_action(action)) {
            return false;
        }
        let argv = [
            gpui.to_string_lossy().into_owned(),
            id.to_owned(),
            "--action".to_owned(),
            action.to_owned(),
        ];
        self.spawn_command(id, &argv);
        true
    }
}
