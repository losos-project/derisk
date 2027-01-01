//! What the top bar shows, worked out for the GPUI bar panel.
//!
//! The panel is another process, so it asks (`{"method":"bar"}`) and gets a [`derisk_bar::Bar`]: the same
//! things, already decided, down to which of the indicators show.

mod press;

use derisk_bar::{Bar, Charge, Chip, Filled, Focused, Hours, Keyboard, Machine, Menu, Room};

use crate::shell::{Shell, WindowMachine};
use derisk_actions::menu;
use derisk_nearest::Nearest;
use derisk_settings_model::{BarPosition, Notch};

/// The size, in pixels, app icons are looked up at: twice the icon's size
/// on the bar, so a scaled output still draws it sharp.
const ICON: u32 = 32;

/// What the bar shows of virtual machines.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Machines {
    /// Those that are on, and whether each is still booting. Empty unless
    /// the person asked to see machines (`machines.show`).
    pub on: Vec<(WindowMachine, bool)>,
    /// The names of the apps opening in one, whether machines show or not:
    /// a boot takes a while, and nothing else would say it is under way.
    pub opening: Vec<String>,
}

impl Shell {
    /// The bar's content now. `tray` is the tray generation the asker
    /// already has; the tray's icons are left out when it is still current.
    #[must_use]
    pub fn bar(&self, tray: Option<u64>) -> Bar {
        let prefs = self.effects.top_bar;
        let focused = self.focused();
        let clock = &self.clock;
        let time = if prefs.clock.hours_24 {
            clock.time_label()
        } else {
            clock.time_label_12h()
        };
        let generation = self.tray.generation();
        let tight = self.profile().is_tight();
        // A narrow screen has them in its dock.
        let menus = if tight {
            (Vec::new(), None)
        } else {
            self.bar_menus()
        };
        Bar {
            overview: self.overview_visible(),
            palette: self.palette_visible(),
            search: prefs.shows.search,
            focused: focused.map(|window| self.bar_window(window, prefs.shows.app_name, tight)),
            menus: menus.0,
            app_menu: menus.1,
            filled: match focused {
                Some(window) if self.menus.is_on_bus(window.get()) => Filled::Opening,
                _ => Filled::Ahead,
            },
            time,
            hours: if prefs.clock.hours_24 {
                Hours::WholeDay
            } else {
                Hours::HalfDay
            },
            date: (prefs.clock.date && !tight).then(|| clock.date_label()),
            battery: self
                .battery
                .filter(|_| prefs.shows.battery)
                .map(|battery| Charge {
                    percent: battery.percent,
                    charging: battery.charging,
                }),
            chips: self.bar_chips(),
            keyboard: Keyboard {
                button: self.profile().touch || self.keyboard_visible(),
                showing: self.keyboard_visible(),
            },
            tray_generation: generation,
            tray: (tray != Some(generation)).then(|| self.tray.items().cloned().collect()),
            room: self.bar_room(),
            // The host, which paints the wallpaper, knows.
            seen: None,
        }
    }

    fn bar_room(&self) -> Room {
        let (prefs, output) = (&self.effects.top_bar, self.output().size);
        let notch = match (self.bar_position(), prefs.notch()) {
            (BarPosition::Top, Notch::Width(width)) => width.into(),
            (BarPosition::Top, Notch::Automatic) => {
                let width: f32 = output.w.nearest();
                (self.notch() * width).round()
            }
            (BarPosition::Bottom, _) => 0.0,
        };
        let room = Room::new((output.h - self.profile().top_bar).nearest(), notch);
        room.tight(self.profile().is_tight())
    }

    /// What is said of `window`: only its app's name on a `tight` bar.
    fn bar_window(&self, window: mcsapi::WindowId, show_icon: bool, tight: bool) -> Focused {
        let (app, title) = self.window_label(window).unwrap_or_default();
        let look = self.apps.look(app);
        Focused {
            window: window.get(),
            title: if title.is_empty() || tight {
                look.name.to_string()
            } else {
                title.to_owned()
            },
            icon: (show_icon && !tight)
                .then(|| icon_file(look.icon))
                .flatten(),
            machine: self.window_machine(window).map(|machine| Machine {
                name: machine.name.clone(),
                rgb: machine.label.rgb(),
            }),
        }
    }

    /// The menus the bar lists, and the focused app's own, which opens
    /// from the title instead.
    fn bar_menus(&self) -> (Vec<Menu>, Option<Menu>) {
        let focused = self.focused();
        let mut menus: Vec<_> = self.menus.bar(focused.map(mcsapi::WindowId::get)).collect();
        let app = focused.and_then(|window| {
            let (app, title) = self.window_label(window).unwrap_or_default();
            let name = self.apps.look(app).name.to_string();
            menu::named_after(&menus, &[title, &name]).then(|| menus.remove(0))
        });
        (menus, app)
    }

    fn bar_chips(&self) -> Vec<Chip> {
        let attention = self.wanting_attention().map(|window| {
            let (app, title) = self.window_label(window).unwrap_or_default();
            let look = self.apps.look(app);
            Chip::Attention {
                window: window.get(),
                app: look.name.to_string(),
                title: title.to_owned(),
                icon: icon_file(look.icon),
            }
        });
        let opening = &self.machines.opening;
        let opening = opening.iter().cloned().map(|app| Chip::Opening { app });
        let on = &self.machines.on;
        let machines = on.iter().map(|(machine, starting)| Chip::Machine {
            machine: Machine {
                name: machine.name.clone(),
                rgb: machine.label.rgb(),
            },
            starting: *starting,
        });
        let working = self.conversation.turns().any(|turn| !turn.is_settled());
        let indicators = self.indicators.shown().cloned().map(Chip::Indicator);
        // Nearest the clock, so that nothing that comes and goes moves them.
        indicators
            .chain(attention)
            .chain(opening)
            .chain(machines)
            .chain(self.kept_awake.then_some(Chip::KeptAwake))
            .chain((!self.failed_units.is_empty()).then_some(Chip::Failed {
                count: self.failed_units.len(),
            }))
            .chain(working.then_some(Chip::Agent { working, unseen: 0 }))
            .collect()
    }
}

/// The icon file for a theme name or path, as text.
fn icon_file(name: &str) -> Option<String> {
    derisk_icons::find(name, ICON).map(|path| path.to_string_lossy().into_owned())
}
