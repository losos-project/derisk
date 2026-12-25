//! What covers the desktop: the overview, the palette, the tour and the keyboard.

use derisk_settings_model::BarPosition;
use mcsapi::Geometry;

use super::{Shell, error::Error};
use crate::adaptive::FormFactor;
use derisk_actions::action::Effect;
use derisk_geom::geom::rect;
use derisk_keyboard as keyboard;

/// Widest the on-screen keyboard gets on a desktop, in logical pixels: keys
/// stretched across a 1920 px screen are too far apart to type on.
pub const KEYBOARD_MAX_WIDTH: i32 = 960;

impl Shell {
    /// Whether the overview is showing.
    #[must_use]
    pub fn overview_visible(&self) -> bool {
        self.overview
    }

    /// Whether the command palette is showing.
    #[must_use]
    pub fn palette_visible(&self) -> bool {
        self.palette
    }

    /// Whether the list of keyboard shortcuts is showing.
    #[must_use]
    pub fn shortcut_help_visible(&self) -> bool {
        self.shortcut_help
    }

    /// Whether the tour of the desktop is showing.
    #[must_use]
    pub fn tutorial_visible(&self) -> bool {
        self.tutorial
    }

    /// [`Action::Tutorial`](derisk_actions::action::Action::Tutorial).
    pub(super) fn show_tutorial(&mut self, visible: Option<bool>) -> Result<Vec<Effect>, Error> {
        let show = visible.unwrap_or(!self.tutorial);
        if show == self.tutorial {
            return Ok(Vec::new());
        }
        self.tutorial = show;
        if show {
            // The tour points at the desktop itself, so nothing
            // else covers it.
            self.palette = false;
            self.overview = false;
            self.shortcut_help = false;
        } else {
            return Ok(vec![Effect::TutorialSeen]);
        }
        Ok(Vec::new())
    }

    /// Whether the on-screen keyboard is showing.
    #[must_use]
    pub fn keyboard_visible(&self) -> bool {
        self.keyboard
    }

    /// Where the on-screen keyboard is drawn while it shows: along the bottom
    /// edge, above a top bar moved to the bottom.
    ///
    /// It is an overlay, not part of the layout: it covers whatever windows
    /// are under it, and only the focused window moves out from under it
    /// (see [`Shell::placements`]). Other windows keep their places, so
    /// showing the keyboard never reshuffles the desktop. On a desktop its
    /// width is capped rather than stretching keys across the whole output.
    #[must_use]
    pub fn keyboard_area(&self) -> Option<Geometry> {
        if !self.keyboard {
            return None;
        }
        let o = self.output;
        let below = if self.effects.top_bar.position == BarPosition::Bottom
            && !self.effects.top_bar.autohide
        {
            self.bar_area().size.h
        } else {
            0
        };
        let height = keyboard::HEIGHT.min(o.size.h - below).max(0);
        let width = if self.profile.form_factor == FormFactor::Desktop {
            o.size.w.min(KEYBOARD_MAX_WIDTH)
        } else {
            o.size.w
        };
        Some(rect(
            o.loc.x + (o.size.w - width) / 2,
            o.loc.y + o.size.h - below - height,
            width,
            height,
        ))
    }
}
