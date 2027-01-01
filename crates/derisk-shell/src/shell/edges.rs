//! The bars along the screen's edges, and what they leave the windows.

use derisk_settings_model::BarPosition;
use mcsapi::Geometry;

use super::Shell;
use derisk_geom::geom::rect;

impl Shell {
    /// Which edge the top bar is on: the one set in [`Effects::top_bar`], and
    /// always the top on a narrow screen, whose bottom has the actions.
    #[must_use]
    pub fn bar_position(&self) -> BarPosition {
        if self.profile.is_tight() {
            BarPosition::Top
        } else {
            self.effects.top_bar.position
        }
    }

    /// Whether the top bar hides until the pointer comes for it, which it
    /// does not on a narrow screen.
    #[must_use]
    pub fn bar_hides(&self) -> bool {
        self.effects.top_bar.autohide && !self.profile.is_tight()
    }

    /// Where the top bar is drawn, on the main monitor: along the edge
    /// [`Shell::bar_position`] says. An auto-hidden bar is drawn here while
    /// revealed.
    #[must_use]
    pub fn bar_area(&self) -> Geometry {
        let o = self.output();
        let bar = self.profile.top_bar.min(o.size.h - 1);
        match self.bar_position() {
            BarPosition::Top => rect(o.loc.x, o.loc.y, o.size.w, bar),
            BarPosition::Bottom => rect(o.loc.x, o.loc.y + o.size.h - bar, o.size.w, bar),
        }
    }

    /// What the windows on the monitor in use have to themselves.
    #[must_use]
    pub fn work_area(&self) -> Geometry {
        self.work_area_in(self.monitor_in_use())
    }

    /// The main monitor minus the top bar.
    #[must_use]
    pub fn main_work_area(&self) -> Geometry {
        self.work_area_in(self.output())
    }

    /// A monitor's area minus the top bar and the [`Shell::dock`], where
    /// those are on it. An
    /// auto-hidden bar slides over windows instead of taking room from them.
    /// The on-screen keyboard takes no room here: it floats over windows
    /// (see [`Shell::keyboard_area`]).
    #[must_use]
    pub fn work_area_in(&self, whole: Geometry) -> Geometry {
        if whole != self.output() {
            return whole;
        }
        let bar = if self.bar_hides() || self.external_bar {
            0
        } else {
            self.bar_area().size.h
        };
        let y = match self.bar_position() {
            BarPosition::Top => whole.loc.y + bar,
            BarPosition::Bottom => whole.loc.y,
        };
        let dock = self.dock().map_or(0, super::Dock::height);
        let height = (whole.size.h - bar - dock).max(1);
        rect(whole.loc.x, y, whole.size.w, height)
    }
}
