//! The Desktop page.

use derisk_settings::{Layout, Profile, Vrr};
use gpui::{AnyElement, Context};

use crate::settings::{SettingsWindow, dial::Dial};

impl SettingsWindow {
    pub(super) fn desktop(&self, cx: &mut Context<Self>) -> AnyElement {
        let d = self.app.settings.desktop;
        let vrr: Vec<(Vrr, &str)> = Vrr::ALL.into_iter().map(|vrr| (vrr, vrr.label())).collect();
        Self::rows(vec![
            self.row(
                "Default layout",
                Self::choose(
                    cx,
                    "layout",
                    &[(Layout::Tall, "Tall"), (Layout::Monocle, "Monocle")],
                    d.layout,
                    |s, layout| s.desktop.layout = layout,
                ),
            ),
            self.row(
                "Window gaps",
                self.dial(
                    cx,
                    Dial::new("gaps", f32::from(d.gaps), 0.0, 64.0).suffix(" px"),
                    |s, v| s.desktop.gaps = Dial::whole(v),
                ),
            ),
            self.row(
                "Workspaces",
                self.dial(
                    cx,
                    Dial::new("workspaces", f32::from(d.workspaces), 1.0, 9.0),
                    |s, v| s.desktop.workspaces = Dial::whole(v),
                ),
            ),
            self.row(
                "Profile",
                Self::pick(
                    cx,
                    "profile",
                    &[
                        (Profile::Automatic, "Automatic"),
                        (Profile::Tablet, "Tablet"),
                        (Profile::Desktop, "Desktop"),
                    ],
                    d.profile,
                    |s, profile| s.desktop.profile = profile,
                ),
            ),
            self.row(
                "Variable refresh rate",
                Self::choose(cx, "vrr", &vrr, d.vrr, |s, vrr| s.desktop.vrr = vrr),
            ),
            self.row(
                "Quick apps",
                Self::check(cx, "ready", "Keep the apps you used last ready", d.ready_apps, |s, on| {
                    s.desktop.ready_apps = on;
                }),
            ),
            self.note_row(
                cx,
                "They open at once instead of in a few seconds. Up to four apps from the Store wait out of sight, with no processor time and no network until you open them. Each takes about 500 MB of memory, and is closed when memory runs short.",
            ),
        ])
    }
}
