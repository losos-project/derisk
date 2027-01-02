//! Taking the settings into the running session.

use derisk_ipc::model;
use derisk_shell::{effects::Effects, palette::History};

use super::{apps::palette_apps, session::Session};

impl Session {
    /// Takes the sizes for a touchscreen when one was plugged in, and for
    /// none when the last one is gone.
    pub(super) fn take_touchscreens(&mut self) {
        if self.settings.poll_touchscreen() {
            self.redraw = true;
            self.apply_output();
            self.apply_theme();
        }
    }

    /// Applies the settings when they have changed.
    pub(super) fn take_settings(&mut self) {
        if let Some(settings) = self.settings.poll() {
            self.redraw = true;
            self.shell.effects = Effects::from_settings(&settings);
            self.shell.set_gaps(settings.desktop.gaps);
            self.shortcuts = settings.shortcuts;
            self.ui.palette.apps =
                palette_apps(&self.core_apps, &self.installed, settings.machines.show);
            self.power = settings.power;
            self.wallpaper.configure(&settings.wallpaper);
            self.enhanced_assistance_configure(&settings.enhanced_assistance);
            let assistant = &settings.assistant;
            self.model = assistant.use_model.then(|| model::Config {
                url: assistant.url.clone(),
                model: assistant.model.clone(),
            });
            self.shell.model = self.model.as_ref().map(|c| c.model.clone());
            if settings.privacy != self.privacy {
                self.privacy = settings.privacy;
                self.background.sweep_soon();
            }
            self.monitors_kept(&settings.monitors);
            self.apply_theme();
        }
        if !self.privacy.remember_recent {
            self.ui.palette.history = History::default();
        }
    }
}
