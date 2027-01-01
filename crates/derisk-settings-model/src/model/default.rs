//! What every setting is until it is changed.

use super::{
    Accent, Appearance, BarClock, BarItems, BarPosition, ColorScheme, Defaults, DesktopPrefs,
    DeviceAccess, FileSearch, Graphics, Input, Layout, LowPower, MachinePrefs, Notch,
    Notifications, PanelOpacity, Power, Privacy, PrivacyDisplay, Profile, Settings, ThemeId,
    TopBar, Vrr, Wallpaper, WindowStyle,
};

use crate::{
    assistant::AssistantPrefs, enhanced_assistance::EnhancedAssistancePrefs, shortcuts::Shortcuts,
};

impl Default for Settings {
    fn default() -> Self {
        Self {
            appearance: Appearance {
                theme: ThemeId::AUTOMATIC,
                scheme: ColorScheme::Dark,
                accent: Accent::System,
                text_scale: 1.0,
                reduce_motion: false,
                settle_motion: true,
                blur: 6,
                panels: PanelOpacity {
                    top_bar: 70,
                    overview: 80,
                    snap_assist: 85,
                },
            },
            top_bar: TopBar {
                position: BarPosition::Top,
                autohide: false,
                notch: Notch::Automatic,
                shows: BarItems {
                    search: true,
                    app_name: true,
                    battery: true,
                },
                clock: BarClock {
                    date: true,
                    hours_24: true,
                },
            },
            windows: WindowStyle {
                corner_radius: 10,
                shadows: true,
            },
            wallpaper: Wallpaper::default(),
            shortcuts: Shortcuts::default(),
            privacy: Privacy {
                devices: DeviceAccess {
                    location: true,
                    camera: true,
                    microphone: true,
                },
                remember_recent: true,
                empty_trash_days: 30,
                redact_screenshots: true,
            },
            privacy_display: PrivacyDisplay::default(),
            search: FileSearch::default(),
            defaults: Defaults::default(),
            desktop: DesktopPrefs {
                layout: Layout::Tall,
                gaps: 5,
                workspaces: 9,
                profile: Profile::Automatic,
                vrr: Vrr::Automatic,
                ready_apps: true,
            },
            input: Input {
                natural_scroll: true,
                tap_to_click: true,
                repeat_delay_ms: 400,
                repeat_rate: 25,
            },
            notifications: Notifications {
                do_not_disturb: false,
                sounds: true,
                lock_screen_previews: false,
            },
            power: Power {
                dim_after_min: 5,
                lock_after_min: 10,
                suspend_after_min: 30,
                low_power: LowPower::OnBattery,
            },
            graphics: Graphics::default(),
            machines: MachinePrefs::default(),
            assistant: AssistantPrefs::default(),
            enhanced_assistance: EnhancedAssistancePrefs::default(),
        }
    }
}
