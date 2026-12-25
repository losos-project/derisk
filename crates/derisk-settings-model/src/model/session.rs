//! Keyboard and pointer, notifications, and power.

/// Keyboard and pointer preferences.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Input {
    /// Content follows the fingers when scrolling.
    pub natural_scroll: bool,
    /// Tap on a touchpad to click.
    pub tap_to_click: bool,
    /// Delay before a held key repeats, 100 to 1000 ms.
    pub repeat_delay_ms: u16,
    /// Repeats per second, 1 to 60.
    pub repeat_rate: u8,
}

/// Notification preferences.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Notifications {
    /// Hide banners; they still go to the notification list.
    pub do_not_disturb: bool,
    /// Play a sound for new notifications.
    pub sounds: bool,
    /// Show message text on the lock screen.
    pub lock_screen_previews: bool,
}

/// Power preferences. Zero minutes means never.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Power {
    /// Minutes of inactivity before the screen dims.
    pub dim_after_min: u16,
    /// Minutes of inactivity before the session locks.
    pub lock_after_min: u16,
    /// Minutes of inactivity before suspending.
    pub suspend_after_min: u16,
    /// When low power mode turns on.
    pub low_power: LowPower,
    /// Draw the desktop with the graphics card instead of the processor.
    /// The processor draws by default, which leaves the card to virtual
    /// machines and games. Read when the session starts.
    pub gpu_rendering: bool,
}

/// When the shell saves power by dropping blur, animations and frame rate.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LowPower {
    /// Never.
    Off,
    /// While running on battery.
    #[default]
    OnBattery,
    /// Always.
    On,
}

impl LowPower {
    /// Every mode, in display order.
    pub const ALL: [Self; 3] = [Self::Off, Self::OnBattery, Self::On];

    /// The mode's label in the Settings app.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::OnBattery => "On battery",
            Self::On => "Always",
        }
    }

    /// Whether low power mode applies, given whether the device runs on
    /// battery right now.
    #[must_use]
    pub const fn active(self, on_battery: bool) -> bool {
        match self {
            Self::Off => false,
            Self::OnBattery => on_battery,
            Self::On => true,
        }
    }
}
