//! Adaptation to the device (form factor) and to the user (habits).

use std::collections::BTreeMap;

use mcsapi::Layout;
use serde::{Deserialize, Serialize};

use derisk_geom::snap::SnapConfig;

/// The gap between tiled windows until Settings says otherwise, in logical
/// pixels: Settings' own default for `desktop.gaps`. Tablets once had 10 and
/// desktops 8; the one setting now covers both.
pub const DEFAULT_GAP: i32 = 5;

/// The broad class of device the shell is running on.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormFactor {
    /// Medium or touch-first screens: larger targets.
    Tablet,
    /// Pointer-first screens.
    Desktop,
}

/// Shell metrics chosen for an output.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Profile {
    /// Detected form factor.
    pub form_factor: FormFactor,
    /// Default tiling layout for workspaces.
    pub layout: Layout,
    /// Gap between tiles, in logical pixels. Settings' `desktop.gaps`
    /// replaces it (see [`crate::shell::Shell::set_gaps`]).
    pub gap: i32,
    /// Height of the top bar (global menu, tray, clock).
    pub top_bar: i32,
    /// Snap trigger distances.
    pub snap: SnapConfig,
    /// Whether the primary input is touch.
    pub touch: bool,
}

impl Profile {
    /// Narrower than this, in logical pixels, the top bar has no room for an
    /// app's menus beside its name.
    const fn least_width() -> i32 {
        600
    }

    /// Whether the screen is too narrow for the menus and for two windows
    /// side by side: the actions are then in a bar at the bottom.
    #[must_use]
    pub fn is_tight(&self) -> bool {
        self.layout == Layout::Monocle
    }

    /// Picks metrics for an output of `width`×`height` logical pixels.
    #[must_use]
    pub fn detect(width: i32, height: i32, touch: bool) -> Self {
        let short = width.min(height);
        let form_factor = if touch && (short < 900 || width < 1600) {
            // Only a touchscreen earns the larger targets. A 1280×800 or
            // 1366×768 laptop driven by a pointer used to land here too and
            // lost a title bar's worth of every window to finger-sized chrome.
            FormFactor::Tablet
        } else {
            FormFactor::Desktop
        };
        let layout = if width < Self::least_width() {
            Layout::Monocle
        } else {
            Layout::Spiral
        };
        match form_factor {
            FormFactor::Tablet => Self {
                form_factor,
                layout,
                gap: DEFAULT_GAP,
                top_bar: 32,
                snap: SnapConfig {
                    edge: 24,
                    corner: 128,
                },
                touch,
            },
            FormFactor::Desktop => Self {
                form_factor,
                layout,
                gap: DEFAULT_GAP,
                // A bar for a pointer is as high as what is in it.
                top_bar: if touch { 28 } else { 24 },
                snap: SnapConfig::default(),
                touch,
            },
        }
    }
}

/// Learns which apps the user launches at which hour, to suggest them.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Habits {
    /// By the app's name in lowercase.
    launches: BTreeMap<String, Launches>,
}

/// One app's launches.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Launches {
    /// As it was written last: a desktop file is found by its exact ID.
    app: String,
    hours: [u32; 24],
}

impl Habits {
    /// Records a launch of `app` during `hour` (0–23).
    pub fn record(&mut self, app: &str, hour: u8) {
        let app = app.trim();
        if app.is_empty() {
            return;
        }
        let launches = self.launches.entry(app.to_lowercase()).or_default();
        app.clone_into(&mut launches.app);
        let slot = &mut launches.hours[usize::from(hour % 24)];
        *slot = slot.saturating_add(1);
    }

    /// Up to `limit` apps, best first, for `hour`.
    ///
    /// Launches in the same hour weigh most, neighbouring hours less, and the
    /// all-day total breaks ties before the name does.
    #[must_use]
    pub fn suggestions(&self, hour: u8, limit: usize) -> Vec<String> {
        let h = usize::from(hour % 24);
        let mut scored: Vec<(u64, &String)> = self
            .launches
            .values()
            .map(|Launches { app, hours }| {
                let at = |i: usize| u64::from(hours[i % 24]);
                let score = 4 * at(h)
                    + 2 * (at(h + 23) + at(h + 1))
                    + hours.iter().copied().map(u64::from).sum::<u64>();
                (score, app)
            })
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
        scored
            .into_iter()
            .take(limit)
            .map(|(_, app)| app.clone())
            .collect()
    }
}
