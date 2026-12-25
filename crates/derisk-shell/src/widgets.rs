//! The overview's widgets: cards from widget plugins (see `derisk-plugin`),
//! and the cards programs register over the agent socket, which the bundled
//! `programs` plugin turns into cards like the others.
//!
//! Every card comes from a plugin: the clock, the calendar, the battery,
//! suggested apps, failed services and the notes are bundled plugins under
//! `plugins/widgets/`, and more can be installed the way palette plugins
//! are. This module builds the [`View`] they are shown ([`view`]) and keeps
//! their cards until what a plugin reads changes ([`Board`]); the overview
//! draws the cards with the theme.
//!
//! A program's card:
//!
//! ```text
//! {"method":"register_widget","widget":{"id":"weather","title":"Weather",
//!   "icon":"weather-clear","rows":[{"type":"text","text":"18 °C, clear"},
//!   {"type":"progress","value":0.4,"label":"Rain 40%"},
//!   {"type":"button","label":"Refresh","item":"refresh"}]}}
//! {"method":"remove_widget","id":"weather"}
//! ```
//!
//! A widget is only data: text, progress bars and buttons, drawn in the
//! shell's theme like the built-in cards, so a program cannot paint over the
//! desktop or style itself out of the theme. Registering the same `id` again
//! replaces the widget, which is how a program keeps it current. On a live
//! session's socket the registering connection owns the widget, hears of
//! button presses as `{"event":"widget","id":"weather","item":"refresh"}`
//! ([`widget_event`]), and takes the widget with it when it closes.

use std::sync::OnceLock;

use derisk_plugin::widget::{Battery, Clock, Plugins, Registration, View};

use crate::shell::Shell;

mod board;
mod custom;
mod registry;

pub use board::Board;
pub use custom::{CustomWidget, MAX_ROWS, MAX_TEXT, WidgetRow};
pub use registry::{CustomWidgets, MAX_WIDGETS, widget_event};

static PLUGINS: OnceLock<Plugins> = OnceLock::new();

/// The overview's widget plugins: the bundled ones, then the system's, then
/// the person's signed ones. Loaded once, on first use; [`preload`] starts
/// that early.
///
/// # Panics
///
/// If the bundled plugins do not load, which is a bug in derisk's build.
pub fn plugins() -> &'static Plugins {
    PLUGINS.get_or_init(|| {
        crate::plugins::with_installed(Plugins::bundled().expect("derisk's bundled widget plugins"))
    })
}

/// Loads [`plugins`] now, so the overview's first opening does not wait
/// for them to compile. For a thread of its own at startup.
pub fn preload() {
    plugins();
}

/// How many suggested apps the view carries.
const SUGGESTED: usize = 5;

/// The desktop as widget plugins see it; each sees only the parts its
/// manifest asks for.
#[must_use]
pub fn view(shell: &Shell) -> View {
    let clock = shell.clock;
    View {
        clock: Clock {
            year: clock.year,
            month: clock.month,
            day: clock.day,
            hour: clock.hour,
            minute: clock.minute,
            weekday: clock.weekday,
            twenty_four_hour: shell.effects.top_bar.clock.hours_24,
        },
        battery: shell.battery.map(|b| Battery {
            percent: b.percent,
            charging: b.charging,
        }),
        suggested: shell.habits.suggestions(clock.hour, SUGGESTED),
        failed_units: shell.failed_units.clone(),
        registered: shell
            .widgets
            .list()
            .iter()
            .map(|w| Registration {
                id: w.id.clone(),
                data: serde_json::to_string(w).unwrap_or_default(),
            })
            .collect(),
    }
}
