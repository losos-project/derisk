//! What the top bar shows, as the session sends it to the bar panel.
//!
//! The bar is a GPUI client the compositor starts as a panel, so it cannot
//! read the shell's state. It asks for a [`Bar`] over the agent socket
//! (`{"method":"bar"}`), draws it, and answers a click with an ordinary
//! `dispatch`. Both sides use these types, so the panel is only a
//! renderer: the session works out what the bar holds, and a theme or a
//! different panel can draw it any way it likes.

#![deny(missing_docs)]

mod chip;
mod focused;
mod indicator;
mod keyboard;
mod menu;
mod pixels;
mod press;
mod tray;

pub use chip::Chip;
pub use focused::{Focused, Machine};
pub use indicator::{Indicator, Page};
pub use keyboard::Keyboard;
pub use menu::{Menu, MenuEntry};
pub use pixels::Pixels;
pub use press::{Drag, Press};
pub use tray::TrayIcon;

use serde::{Deserialize, Serialize};

/// A battery's charge.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Charge {
    /// Charge, 0 to 100.
    pub percent: u8,
    /// Whether it is charging.
    pub charging: bool,
}

/// When an app fills in its menus.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Filled {
    /// Before anybody opens them: the bar has what they hold.
    #[default]
    Ahead,
    /// Some only as they open, so each is asked for once more then.
    Opening,
}

/// How the clock counts the hours.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hours {
    /// From 0 to 23: `15:00`.
    #[default]
    WholeDay,
    /// To 12, twice: `3:00 PM`.
    HalfDay,
}

/// The bar's whole content, at one moment.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bar {
    /// Whether the overview is showing.
    pub overview: bool,
    /// Whether the command palette is showing.
    pub palette: bool,
    /// Whether the bar has a search button (a setting).
    pub search: bool,
    /// The focused window, when there is one.
    pub focused: Option<Focused>,
    /// The focused window's global menus, left to right, without its app's
    /// own, which opens from the title.
    pub menus: Vec<Menu>,
    /// The focused app's own menu, the one named after it: it opens when
    /// the title is clicked.
    pub app_menu: Option<Menu>,
    /// When the app fills in its menus.
    #[serde(default)]
    pub filled: Filled,
    /// The time, in the format the person chose.
    pub time: String,
    /// The hours that counts, for the calendar to do the same.
    #[serde(default)]
    pub hours: Hours,
    /// The date beside it, when the person wants one.
    pub date: Option<String>,
    /// The battery, when there is one and the person wants it shown.
    pub battery: Option<Charge>,
    /// What wants a look, left to right.
    pub chips: Vec<Chip>,
    /// The on-screen keyboard and its button.
    #[serde(flatten)]
    pub keyboard: Keyboard,
    /// Changes whenever a tray item does.
    pub tray_generation: u64,
    /// The tray's items, or `None` when `tray_generation` is the one the
    /// panel asked about, and so it already has them.
    pub tray: Option<Vec<TrayIcon>>,
    /// How much of the screen is under the bar, for its menus, or 0 from a
    /// session that does not say.
    #[serde(default)]
    pub room: f32,
    /// How wide the display's notch is, in the middle of the bar, or 0
    /// without one.
    #[serde(default)]
    pub notch: f32,
    /// The colour the bar has on screen, when the wallpaper shows through
    /// it, for what is on it to stand out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<[u8; 3]>,
}

impl Bar {
    /// Sets how many of the agent's answers are unseen. The agent's chip
    /// shows them even when the agent is idle, so it is added if need be.
    pub fn agent_unseen(&mut self, count: usize) {
        let chip = self.chips.iter_mut().find_map(|chip| match chip {
            Chip::Agent { unseen, .. } => Some(unseen),
            _ => None,
        });
        match chip {
            Some(unseen) => *unseen = count,
            None if count > 0 => self.chips.push(Chip::Agent {
                working: false,
                unseen: count,
            }),
            None => {}
        }
    }

    /// The request line that asks for the bar, giving the tray generation
    /// the panel already holds so the session does not send its icons again.
    #[must_use]
    pub fn request(tray_generation: Option<u64>) -> String {
        match tray_generation {
            Some(generation) => format!(r#"{{"method":"bar","tray":{generation}}}"#),
            None => r#"{"method":"bar"}"#.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bar_round_trips_through_json() {
        let bar = Bar {
            search: true,
            time: "12:30".into(),
            chips: vec![Chip::Failed { count: 2 }, Chip::KeptAwake],
            tray: Some(vec![]),
            keyboard: Keyboard {
                button: true,
                showing: false,
            },
            ..Bar::default()
        };
        let text = serde_json::to_string(&bar).unwrap();
        assert!(text.contains(r#""keyboard_button":true,"keyboard":false"#));
        assert_eq!(serde_json::from_str::<Bar>(&text).unwrap(), bar);
    }

    #[test]
    fn unseen_answers_show_the_agents_chip_even_when_it_is_idle() {
        let mut bar = Bar::default();
        bar.agent_unseen(0);
        assert_eq!(bar.chips.len(), 0);
        bar.agent_unseen(2);
        assert_eq!(
            bar.chips,
            [Chip::Agent {
                working: false,
                unseen: 2
            }]
        );
        bar.chips = vec![Chip::Agent {
            working: true,
            unseen: 0,
        }];
        bar.agent_unseen(1);
        assert_eq!(
            bar.chips,
            [Chip::Agent {
                working: true,
                unseen: 1
            }]
        );
    }

    #[test]
    fn the_request_names_the_tray_generation_it_holds() {
        assert_eq!(Bar::request(None), r#"{"method":"bar"}"#);
        assert_eq!(Bar::request(Some(4)), r#"{"method":"bar","tray":4}"#);
    }
}
