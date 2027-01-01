//! What covers the desktop: the overview, the palette, the tour and the keyboard.

use derisk_settings_model::BarPosition;
use mcsapi::Geometry;

use super::Shell;
use crate::adaptive::FormFactor;
use derisk_actions::action::Effect;
use derisk_geom::geom::rect;
use derisk_keyboard as keyboard;

/// Widest the on-screen keyboard gets on a desktop, in logical pixels: keys
/// stretched across a 1920 px screen are too far apart to type on.
pub const KEYBOARD_MAX_WIDTH: i32 = 960;

/// Something that shows over the windows.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Overlay {
    /// The workspaces and their windows.
    Overview,
    /// The command palette.
    Palette,
    /// The list of keyboard shortcuts.
    ShortcutHelp,
    /// The tour of the desktop.
    Tutorial,
    /// The on-screen keyboard (see [`Shell::keyboard_area`]).
    Keyboard,
}

impl Shell {
    fn shows(&self, overlay: Overlay) -> bool {
        self.overlays.contains(&overlay)
    }

    /// Shows `overlay` or hides it, whichever it is not when `visible` does
    /// not say.
    pub(super) fn show(&mut self, overlay: Overlay, visible: Option<bool>) {
        if visible.unwrap_or(!self.shows(overlay)) {
            self.overlays.insert(overlay);
        } else {
            self.overlays.remove(&overlay);
        }
        // These two cover the windows, so one being dragged is let go, and
        // the app's actions are folded.
        if matches!(overlay, Overlay::Overview | Overlay::Palette) {
            self.drag = None;
            self.actions_of = None;
        }
    }

    /// Hides what is over everything else. Returns whether anything was.
    pub(super) fn hide_topmost(&mut self) -> bool {
        [
            Overlay::Keyboard,
            Overlay::ShortcutHelp,
            Overlay::Palette,
            Overlay::Overview,
        ]
        .iter()
        .any(|overlay| self.overlays.remove(overlay))
    }

    /// Hides what the app's actions would be under.
    pub(super) fn clear_for_actions(&mut self) {
        self.overlays.remove(&Overlay::Keyboard);
        self.overlays.remove(&Overlay::Palette);
    }

    /// Whether the overview is showing.
    #[must_use]
    pub fn overview_visible(&self) -> bool {
        self.shows(Overlay::Overview)
    }

    /// Whether the command palette is showing.
    #[must_use]
    pub fn palette_visible(&self) -> bool {
        self.shows(Overlay::Palette)
    }

    /// Whether the list of keyboard shortcuts is showing.
    #[must_use]
    pub fn shortcut_help_visible(&self) -> bool {
        self.shows(Overlay::ShortcutHelp)
    }

    /// Whether the tour of the desktop is showing.
    #[must_use]
    pub fn tutorial_visible(&self) -> bool {
        self.shows(Overlay::Tutorial)
    }

    /// [`Action::Tutorial`](derisk_actions::action::Action::Tutorial).
    pub(super) fn show_tutorial(&mut self, visible: Option<bool>) -> Vec<Effect> {
        let showing = self.tutorial_visible();
        let show = visible.unwrap_or(!showing);
        if show == showing {
            return Vec::new();
        }
        if !show {
            self.overlays.remove(&Overlay::Tutorial);
            return vec![Effect::TutorialSeen];
        }
        // The tour points at the desktop itself, so nothing else covers it,
        // but the keyboard may stay.
        self.overlays.retain(|over| *over == Overlay::Keyboard);
        self.overlays.insert(Overlay::Tutorial);
        Vec::new()
    }

    /// Whether the on-screen keyboard is showing.
    #[must_use]
    pub fn keyboard_visible(&self) -> bool {
        self.shows(Overlay::Keyboard)
    }

    /// Where the on-screen keyboard is drawn while it shows: along the bottom
    /// edge, above a top bar moved to the bottom or a narrow screen's buttons.
    ///
    /// It is an overlay, not part of the layout: it covers whatever windows
    /// are under it, and only the focused window moves out from under it
    /// (see [`Shell::placements`]). Other windows keep their places, so
    /// showing the keyboard never reshuffles the desktop. On a desktop its
    /// width is capped rather than stretching keys across the whole output.
    #[must_use]
    pub fn keyboard_area(&self) -> Option<Geometry> {
        if !self.keyboard_visible() {
            return None;
        }
        let o = self.output();
        let below = if let Some(dock) = self.dock() {
            dock.buttons()
        } else if self.bar_position() == BarPosition::Bottom && !self.bar_hides() {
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
