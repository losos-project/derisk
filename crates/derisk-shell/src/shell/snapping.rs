//! Snapping, floating and maximizing a window.

use mcsapi::{Geometry, WindowId};

use super::{
    Shell,
    error::Error,
    window::{Layer, Mode},
};
use derisk_actions::action::{Action, Effect};
use derisk_geom::{
    geom::centered,
    snap::{Direction, Nudge, SnapZone},
};

/// After snapping, the other windows offered for the complementary zone.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SnapAssist {
    /// Zone to fill.
    pub zone: SnapZone,
    /// Its frame.
    pub frame: Geometry,
    /// Candidate windows.
    pub candidates: Vec<WindowId>,
}

impl Shell {
    /// The pending Snap Assist offer, if any.
    #[must_use]
    pub fn snap_assist(&self) -> Option<&SnapAssist> {
        self.snap_assist.as_ref()
    }

    /// Dismisses the Snap Assist offer.
    pub fn dismiss_snap_assist(&mut self) {
        self.snap_assist = None;
    }

    pub(super) fn snap(&mut self, window: WindowId, zone: SnapZone) -> Result<(), Error> {
        if zone == SnapZone::Maximize {
            let info = self.info_mut(window)?;
            if info.mode != (Mode::Snapped { zone }) {
                info.before_maximize = Some(info.mode);
            }
        }
        self.set_mode(window, Mode::Snapped { zone })?;
        self.focus(window)?;
        self.offer_snap_assist(window, zone);
        Ok(())
    }

    fn offer_snap_assist(&mut self, snapped: WindowId, zone: SnapZone) {
        let assist = self
            .snap_assist
            .take()
            .filter(|a| a.zone == zone && a.candidates.contains(&snapped));
        if assist.is_some() {
            // The offer was just accepted.
            return;
        }
        self.snap_assist = zone.complement().and_then(|zone| {
            let candidates: Vec<WindowId> = self
                .desktop
                .active()
                .windows()
                .filter(|w| *w != snapped && !self.is_minimized(*w))
                .filter(|w| self.mode(*w) != Some(Mode::Snapped { zone }))
                .collect();
            (!candidates.is_empty()).then(|| SnapAssist {
                zone,
                frame: zone.geometry(self.work_area(), self.profile.gap),
                candidates,
            })
        });
    }

    /// [`Action::Nudge`].
    pub(super) fn nudge(
        &mut self,
        window: Option<u64>,
        direction: Direction,
    ) -> Result<Vec<Effect>, Error> {
        let w = self.target(window)?;
        let current = match self.windows[&w].mode {
            Mode::Snapped { zone } => Some(zone),
            _ => None,
        };
        match SnapZone::nudge(current, direction) {
            Nudge::Snap(zone) => self.snap(w, zone)?,
            Nudge::Restore => {
                let back = self.windows[&w].before_maximize.unwrap_or(Mode::Tiled);
                match back {
                    Mode::Floating { .. } => self.float(w)?,
                    other => self.set_mode(w, other)?,
                }
            }
            Nudge::Minimize => {
                return self.apply(Action::Minimize {
                    window: Some(w.get()),
                });
            }
        }
        Ok(Vec::new())
    }

    /// [`Action::ToggleMaximize`].
    pub(super) fn toggle_maximize(&mut self, window: Option<u64>) -> Result<Vec<Effect>, Error> {
        let w = self.target(window)?;
        let info = &self.windows[&w];
        if info.mode
            == (Mode::Snapped {
                zone: SnapZone::Maximize,
            })
        {
            match info.before_maximize.unwrap_or(Mode::Tiled) {
                Mode::Floating { .. } => self.float(w)?,
                other => self.set_mode(w, other)?,
            }
        } else {
            self.snap(w, SnapZone::Maximize)?;
            self.snap_assist = None;
        }
        Ok(Vec::new())
    }

    pub(super) fn set_mode(&mut self, window: WindowId, mode: Mode) -> Result<(), Error> {
        let info = self.info_mut(window)?;
        if let Mode::Floating { frame } = info.mode {
            info.restore = Some(frame.into());
        }
        if mode
            != (Mode::Snapped {
                zone: SnapZone::Maximize,
            })
        {
            info.before_maximize = None;
        }
        info.mode = mode;
        if info.layer == Layer::Spare {
            info.layer = Layer::Usual;
        }
        Ok(())
    }

    pub(super) fn float(&mut self, window: WindowId) -> Result<(), Error> {
        let frame = self.windows[&window]
            .restore
            .unwrap_or_else(|| self.default_float());
        self.set_mode(
            window,
            Mode::Floating {
                frame: frame.into(),
            },
        )
    }

    pub(super) fn default_float(&self) -> Geometry {
        let area = self.work_area();
        centered(area, area.size.w * 3 / 5, area.size.h * 7 / 10)
    }
}
