//! Translucent, blurred panels and low power mode.
//!
//! [`Effects`] holds what the user picked in the Settings app (blur
//! strength, per-panel opacity, when to save power); [`Effects::resolve`]
//! combines it with the battery into a [`Look`] for this frame. In low power
//! mode the blur, window shadows and animations go away, panels turn nearly
//! opaque so text stays readable without the blur, and on a display faster
//! than [`LOW_POWER_MIN_FPS`] the session draws fewer frames, but never
//! fewer than that. Otherwise the session renders once per refresh of the
//! display; the compositor turns the floor into a rate the display shows
//! evenly, using [`Look::vrr`].
//!
//! ```
//! use derisk_shell::{effects::Effects, overview::Battery};
//! use derisk_settings_model::LowPower;
//!
//! let effects = Effects { low_power: LowPower::OnBattery, ..Effects::default() };
//! let plugged = effects.resolve(Some(Battery { percent: 80, charging: true, discharging: false }));
//! let unplugged = effects.resolve(Some(Battery { percent: 80, charging: false, discharging: true }));
//! assert!(plugged.blur > 0 && !plugged.low_power);
//! assert!(unplugged.low_power && unplugged.blur == 0);
//! assert_eq!((plugged.min_fps, unplugged.min_fps), (None, Some(60)));
//! ```

use derisk_settings_model::{LowPower, PanelOpacity, Settings, TopBar, Vrr, WindowStyle};
use mcsapi::Geometry;

use crate::overview::Battery;

mod watch;

pub use watch::SettingsWatch;

/// The fewest frames per second low power mode draws. It used to be a cap
/// of 30, which halved the frame rate on every 60 Hz laptop; the savings
/// now come from what each frame no longer draws (blur, shadows,
/// animation), and only a faster display drops to a slower even rate.
pub const LOW_POWER_MIN_FPS: u32 = 60;

/// The least panel opacity in low power mode, where nothing is blurred.
const LOW_POWER_MIN_OPACITY: f32 = 0.97;

/// The user's effect preferences.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Effects {
    /// Blur strength under translucent panels, 0 (off) to 10.
    pub blur: u8,
    /// Opacity of each panel in percent.
    pub panels: PanelOpacity,
    /// Replace motion with cross-fades.
    pub reduce_motion: bool,
    /// Quicken motion as the person gets used to the desktop.
    pub settle_motion: bool,
    /// When low power mode turns on.
    pub low_power: LowPower,
    /// Whether the display has variable refresh rate.
    pub vrr: Vrr,
    /// The top bar's position and contents.
    pub top_bar: TopBar,
    /// Window frame corners and shadows.
    pub windows: WindowStyle,
    /// The palette's web search engine, once one is chosen.
    pub search: Option<derisk_settings_model::choice::SearchEngine>,
}

impl Default for Effects {
    fn default() -> Self {
        Self::from_settings(&Settings::default())
    }
}

/// Effects in force for one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// Whether low power mode is on.
    pub low_power: bool,
    /// Blur strength for panels, 0 for none.
    pub blur: u8,
    /// Top bar opacity, 0–1.
    pub top_bar: f32,
    /// Overview backdrop opacity, 0–1.
    pub overview: f32,
    /// Snap Assist opacity, 0–1.
    pub snap_assist: f32,
    /// Whether to animate (the startup sequence).
    pub animate: bool,
    /// Whether windows cast shadows.
    pub shadows: bool,
    /// The fewest frames per second when there may be fewer than one per
    /// refresh; `None` renders once per refresh.
    pub min_fps: Option<u32>,
    /// The user's variable refresh rate choice: `Some` overrides what the
    /// compositor detects, `None` keeps it.
    pub vrr: Option<bool>,
}

/// An area of the screen to blur under a panel, in logical pixels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BlurArea {
    /// The panel's area.
    pub area: Geometry,
    /// The panel's corner radius.
    pub corner_radius: u8,
    /// Blur strength, 1–10.
    pub strength: u8,
}

impl Effects {
    /// Takes the effect preferences from the Settings app's model.
    #[must_use]
    pub fn from_settings(settings: &Settings) -> Self {
        let a = &settings.appearance;
        Self {
            blur: a.blur.min(10),
            panels: a.panels,
            reduce_motion: a.reduce_motion,
            settle_motion: a.settle_motion,
            low_power: settings.power.low_power,
            vrr: settings.desktop.vrr,
            top_bar: settings.top_bar,
            windows: settings.windows,
            search: settings.defaults.search,
        }
    }

    /// The effects for this frame. A device without a battery is never on
    /// battery.
    #[must_use]
    pub fn resolve(&self, battery: Option<Battery>) -> Look {
        let on_battery = battery.is_some_and(|b| b.discharging);
        let low_power = self.low_power.active(on_battery);
        let opacity = |percent: u8| {
            let o = f32::from(percent.clamp(20, 100)) / 100.0;
            if low_power {
                o.max(LOW_POWER_MIN_OPACITY)
            } else {
                o
            }
        };
        Look {
            low_power,
            blur: if low_power { 0 } else { self.blur },
            top_bar: opacity(self.panels.top_bar),
            overview: opacity(self.panels.overview),
            snap_assist: opacity(self.panels.snap_assist),
            animate: !low_power && !self.reduce_motion,
            shadows: !low_power && self.windows.shadows,
            min_fps: low_power.then_some(LOW_POWER_MIN_FPS),
            vrr: match self.vrr {
                Vrr::Automatic => None,
                Vrr::On => Some(true),
                Vrr::Off => Some(false),
            },
        }
    }
}

#[cfg(test)]
mod tests;
