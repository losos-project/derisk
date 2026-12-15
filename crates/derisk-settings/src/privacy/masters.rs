//! What switching a device off does to the Flatpak apps.

use super::state::PrivacyUi;
use crate::{flatpak::Portal, model::Privacy};

impl PrivacyUi {
    /// Denies, or forgets, a device for every Flatpak app after its master
    /// switch changed. Returns a line for the status bar.
    pub fn apply_masters(&mut self, before: &Privacy, after: &Privacy) -> Option<String> {
        let changed: Vec<(Portal, bool)> = [
            (Portal::Location, before.location, after.location),
            (Portal::Camera, before.camera, after.camera),
            (Portal::Microphone, before.microphone, after.microphone),
        ]
        .into_iter()
        .filter(|(_, b, a)| b != a)
        .map(|(p, _, a)| (p, a))
        .collect();
        if changed.is_empty() {
            return None;
        }
        self.scan(false);
        let apps = self.apps.clone().unwrap_or_default();
        let mut failed = self.notice.as_ref().map(|(why, _)| why.clone());
        if let Some(installation) = &mut self.installation {
            for app in &apps {
                for (portal, on) in &changed {
                    let result = installation.set_portal(&app.id, *portal, (!on).then_some(false));
                    if let Err(e) = result {
                        failed.get_or_insert(e);
                    }
                }
            }
        }
        self.portals = None;
        Some(match failed {
            Some(e) => format!("Saved, but Flatpak apps were not updated: {e}"),
            _ => format!("Saved; {} Flatpak app(s) updated", apps.len()),
        })
    }
}
