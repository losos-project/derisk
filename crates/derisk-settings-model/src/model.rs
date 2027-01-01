//! The settings themselves, and the file they are kept in.

mod appearance;
mod default;
mod fit;
mod graphics;
mod monitors;
mod privacy;
mod programs;
mod session;
mod shell;
mod text;
mod theme;
mod wallpaper;

use std::{
    io,
    path::{Path, PathBuf},
};

use derisk_sys::fs;

use crate::{
    assistant::AssistantPrefs, enhanced_assistance::EnhancedAssistancePrefs, shortcuts::Shortcuts,
};

pub use appearance::{Accent, Appearance, ColorScheme, PanelOpacity};
pub use fit::Fit;
pub use graphics::Graphics;
pub use monitors::{MonitorPrefs, MonitorUse, Monitors, ScreenMode};
pub use privacy::{CoverWhen, DeviceAccess, FileSearch, Privacy, PrivacyDisplay};
pub use programs::{Defaults, MachinePrefs, machine_name};
pub use session::{Input, LowPower, Notifications, Power};
pub use shell::{
    BarClock, BarItems, BarPosition, DesktopPrefs, Layout, Notch, TopBar, Vrr, WindowStyle,
};
pub use text::Warning;
pub use theme::ThemeId;
pub use wallpaper::{Rgb, Wallpaper, WallpaperKind, web_background_url};

/// All derisk preferences.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Appearance.
    pub appearance: Appearance,
    /// The top bar.
    pub top_bar: TopBar,
    /// Window frames.
    pub windows: WindowStyle,
    /// The desktop background.
    pub wallpaper: Wallpaper,
    /// Rebindable keyboard shortcuts.
    pub shortcuts: Shortcuts,
    /// Device access, history and trash.
    pub privacy: Privacy,
    /// The privacy display.
    pub privacy_display: PrivacyDisplay,
    /// File search.
    pub search: FileSearch,
    /// The default browser and search engine.
    pub defaults: Defaults,
    /// Window management.
    pub desktop: DesktopPrefs,
    /// The monitors.
    pub monitors: Monitors,
    /// Keyboard and pointer.
    pub input: Input,
    /// Notifications.
    pub notifications: Notifications,
    /// Power.
    pub power: Power,
    /// The graphics card.
    pub graphics: Graphics,
    /// Virtual machines.
    pub machines: MachinePrefs,
    /// The palette's assistant.
    pub assistant: AssistantPrefs,
    /// Enhanced Assistance, the agent that works on the screen.
    pub enhanced_assistance: EnhancedAssistancePrefs,
}

impl Settings {
    /// Loads a settings file. A missing file yields the defaults.
    ///
    /// # Errors
    /// When the file is there but cannot be read.
    pub fn load(path: &Path) -> io::Result<(Self, Vec<Warning>)> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Self::parse(&text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok((Self::default(), vec![])),
            Err(error) => Err(error),
        }
    }

    /// Writes the settings file atomically, creating its directory.
    ///
    /// # Errors
    /// When the file or its directory cannot be written.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut temporary = path.as_os_str().to_owned();
        temporary.push(".tmp");
        let temporary = PathBuf::from(temporary);
        fs::write(&temporary, self.to_text())?;
        fs::rename(&temporary, path)
    }
}

/// Where derisk keeps its settings: `$XDG_CONFIG_HOME/derisk/settings.conf`,
/// falling back to `~/.config`. `None` when neither variable is set.
pub fn default_path() -> Option<PathBuf> {
    let config = derisk_sys::env::var_os("XDG_CONFIG_HOME")
        .filter(|dir| Path::new(dir).is_absolute())
        .map(PathBuf::from)
        .or_else(|| derisk_sys::env::var_os("HOME").map(|home| Path::new(&home).join(".config")))?;
    Some(config.join("derisk").join("settings.conf"))
}
