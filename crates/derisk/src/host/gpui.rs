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
            .is_some_and(|program| program.shipped() && (path.is_none() || program.opens_files()));
        if !ported {
            return false;
        }
        let mut argv = vec![gpui.to_string_lossy().into_owned(), id.to_owned()];
        argv.extend(path.map(|path| path.to_string_lossy().into_owned()));
        self.spawn_command(id, &argv);
        true
    }

    /// Opens `id` as a `derisk-gpui` window on the page `action` names, for
    /// the apps whose desktop actions are pages (Settings), and says whether
    /// it did.
    pub(super) fn spawn_gpui_action(&mut self, id: &str, action: &str) -> bool {
        let Some(gpui) = self.gpui.clone() else {
            return false;
        };
        let ported = derisk_gpui::Program::from_id(id)
            .is_some_and(|program| program.shipped() && program.takes_action());
        if !ported {
            return false;
        }
        let argv = [
            gpui.to_string_lossy().into_owned(),
            id.to_owned(),
            action.to_owned(),
        ];
        self.spawn_command(id, &argv);
        true
    }
}
