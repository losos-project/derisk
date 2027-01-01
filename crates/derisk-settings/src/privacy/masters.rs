//! What switching a device off does to the Flatpak apps.

use super::state::PrivacyUi;
use crate::flatpak::{self, Portal};
use derisk_settings_model::Privacy;
use derisk_words::t;

impl PrivacyUi {
    /// Denies, or forgets, a device for every Flatpak app after its master
    /// switch changed. Returns a line for the status bar.
    pub fn apply_masters(&mut self, before: &Privacy, after: &Privacy) -> Option<String> {
        let changed: Vec<(Portal, bool)> = [
            (
                Portal::Location,
                before.devices.location,
                after.devices.location,
            ),
            (Portal::Camera, before.devices.camera, after.devices.camera),
            (
                Portal::Microphone,
                before.devices.microphone,
                after.devices.microphone,
            ),
        ]
        .into_iter()
        .filter(|(_, b, a)| b != a)
        .map(|(p, _, a)| (p, a))
        .collect();
        if changed.is_empty() {
            return None;
        }
        self.scan();
        let apps = self.apps.clone().unwrap_or_default();
        let mut failed = None;
        for app in &apps {
            for (portal, on) in &changed {
                if let Err(e) = flatpak::set_portal(&app.id, *portal, (!on).then_some(false)) {
                    failed.get_or_insert(e.0);
                }
            }
        }
        self.portals = None;
        Some(match failed {
            Some(e) => t!(
                "Saved, but Flatpak apps were not updated: %{error}",
                error = e
            ),
            _ if apps.len() == 1 => t!("Saved; 1 Flatpak app updated").to_owned(),
            _ => t!("Saved; %{count} Flatpak apps updated", count = apps.len()),
        })
    }
}
