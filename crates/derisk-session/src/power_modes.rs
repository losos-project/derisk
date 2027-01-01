//! The power modes in the command palette, and what came of picking one.

use derisk_words::t;
use std::time::Instant;

use derisk_branding::Branding;
use derisk_shell::notification_stack::Incoming;
use tracing::debug;

use super::{SHELL, Session};
use derisk_services::power;

impl Session {
    /// Puts the modes last read in the palette, and says so when a switch
    /// failed.
    pub(super) fn poll_power_modes(&mut self) {
        let Some(read) = self.power_modes.poll() else {
            return;
        };
        if let Some(why) = read.failed {
            let card = Incoming {
                app_name: Branding::system().name().into(),
                summary: t!("Could not change the power mode").into(),
                body: why,
                expire_timeout: -1,
                ..Incoming::default()
            };
            self.notifications.notify(card, Instant::now());
        }
        // Without power-profiles-daemon there is nothing to switch, so
        // there are no rows rather than dead ones.
        let sources = &mut self.shell.palette_sources;
        let shown = match read.profiles {
            Some(profiles) => {
                sources.register(power::SOURCE.into(), power::palette(&profiles), Some(SHELL))
            }
            None => sources.remove(power::SOURCE, Some(SHELL)),
        };
        if let Err(e) = shown {
            debug!(error = e, "power modes are not in the palette");
        }
    }
}
