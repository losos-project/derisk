//! derisk's settings: appearance, desktop, input, notification, and power
//! preferences, stored as `key = value` lines in
//! `$XDG_CONFIG_HOME/derisk/settings.conf`.
//!
//! [`Settings`] is the model the shell and the apps read; the app that edits
//! it is `derisk-settings`.
//!
//! ```
//! use derisk_settings_model::{Accent, Settings};
//!
//! let (settings, warnings) = Settings::parse("appearance.accent = sky\nbogus = 1\n");
//! assert_eq!(settings.appearance.accent, Accent::Sky);
//! assert_eq!(warnings.len(), 1);
//! assert_eq!(Settings::parse(&settings.to_text()).0, settings);
//! ```

#![deny(missing_docs)]

mod assistant;
mod candidates;
pub mod choice;
mod enhanced_assistance;
pub mod familiarity;
mod model;
mod shortcuts;
mod thumbs;

pub use assistant::{AssistantPrefs, model_name, model_server_url};
pub use candidates::{IMAGE_EXTENSIONS, candidates, wallpaper_dirs};
pub use enhanced_assistance::{ActionSpeed, EnhancedAssistancePrefs, PillPlace};
pub use model::{
    Accent, Appearance, BarClock, BarItems, BarPosition, ColorScheme, CoverWhen, Defaults,
    DesktopPrefs, DeviceAccess, FileSearch, Fit, Input, Layout, LowPower, MachinePrefs,
    MonitorPrefs, MonitorUse, Monitors, Notch, Notifications, PanelOpacity, Power, Privacy,
    PrivacyDisplay, Rgb, ScreenMode, Settings, ThemeId, TopBar, Vrr, Wallpaper, WallpaperKind,
    Warning, WindowStyle, default_path, machine_name, web_background_url,
};
pub use shortcuts::{
    Chord, Group, KeyName, Keys, Modifier, Modifiers, Resolved, Shortcut, Shortcuts,
};
pub use thumbs::{Thumbnail, thumbnail_rgba};
