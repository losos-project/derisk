//! Whether a new window still gets a tile, where one without a tile goes,
//! and which windows make way for a tile that is picked.

use std::collections::BTreeSet;

use mcsapi::{Geometry, Layout, WindowId};

use super::{
    Shell,
    window::{Layer, Mode},
};
use derisk_geom::{
    geom::{centered, gap_insets, inset_sides, rect},
    snap::SnapZone,
};

impl Shell {
    /// The smallest tile a new window may leave behind, its gaps included.
    /// Smaller ones cut off what an app shows, so the window floats instead.
    const fn smallest_tile() -> (i32, i32) {
        (400, 300)
    }

    /// The zones every other one is made of.
    const fn quarters() -> [SnapZone; 4] {
        use SnapZone::{BottomLeft, BottomRight, TopLeft, TopRight};
        [TopLeft, TopRight, BottomLeft, BottomRight]
    }

    /// How `window`, which is new, is placed on the active workspace. Tiled
    /// windows are drawn under snapped ones, so beside two halves a tile
    /// showed only as the gaps between them. Over snapped windows it floats
    /// instead, and so it does when the tiles would get too small.
    pub(super) fn arriving(&self, window: WindowId) -> (Mode, Layer) {
        let over_snapped = self.desktop.active().windows().any(|w| {
            !self.is_minimized(w) && matches!(self.windows[&w].mode, Mode::Snapped { .. })
        });
        let float = || Mode::Floating {
            frame: self.free_float().into(),
        };
        if over_snapped {
            (float(), Layer::Usual)
        } else if self.has_tile_for(window) {
            (Mode::Tiled, Layer::Usual)
        } else {
            (float(), Layer::Spare)
        }
    }

    /// Whether every tile stays large enough with `window` among them.
    fn has_tile_for(&self, window: WindowId) -> bool {
        let ws = self.desktop.active();
        if ws.layout() == Layout::Monocle {
            return true;
        }
        let tiled = ws
            .windows()
            .filter(|w| !self.is_minimized(*w) && self.windows[w].mode == Mode::Tiled);
        let area = self.work_area_in(self.area_of(ws.id()));
        let ((before, after), _) = gap_insets(self.profile.gap);
        let windows: Vec<WindowId> = tiled.chain([window]).collect();
        let (w, h) = Self::smallest_tile();
        // A lone window has the work area, however small that is. Where no
        // tiles fit at all, the topmost window fills it as in monocle.
        windows.len() == 1
            || ws
                .layout()
                .arrange(inset_sides(area, before, after), windows)
                .map_or(true, |mut tiles| {
                    tiles.all(|t| t.geometry.size.w >= w && t.geometry.size.h >= h)
                })
    }

    /// The default floating frame, moved 32 px down and to the right for as
    /// long as another floating window has that corner, so none opens
    /// exactly over another.
    fn free_float(&self) -> Geometry {
        let area = self.work_area();
        let (size, (w, h)) = (self.default_float().size, Self::smallest_tile());
        // Three fifths of a narrow screen would be as useless as the tile.
        let (w, h) = (size.w.max(w), size.h.max(h));
        let first = centered(area, w.min(area.size.w), h.min(area.size.h));
        let taken = |at: Geometry| {
            self.desktop.active().windows().any(|w| {
                let info = &self.windows[&w];
                let Mode::Floating { frame } = info.mode else {
                    return false;
                };
                !info.minimized && Geometry::from(frame).loc == at.loc
            })
        };
        let stepped = (0..).step_by(32).map(|by| {
            let (x, y) = (first.loc.x + by, first.loc.y + by);
            rect(x, y, first.size.w, first.size.h)
        });
        let inside = |at: &Geometry| {
            at.loc.x + at.size.w <= area.loc.x + area.size.w
                && at.loc.y + at.size.h <= area.loc.y + area.size.h
        };
        stepped
            .take_while(inside)
            .find(|at| !taken(*at))
            .unwrap_or(first)
    }

    /// The windows among `members` that were used before `window` and make
    /// way for its `tile`: first the snapped ones that would together hide
    /// all of it, which go under every tile, then those that float only for
    /// want of room, which go behind this one.
    pub(super) fn making_way(
        &self,
        window: WindowId,
        tile: Geometry,
        members: &BTreeSet<WindowId>,
        area: Geometry,
    ) -> (Vec<WindowId>, Vec<WindowId>) {
        let older = self.stack.iter().copied().take_while(|w| *w != window);
        let older = older.filter(|w| members.contains(w) && !self.is_minimized(*w));
        let (spare, others): (Vec<_>, Vec<_>) =
            older.partition(|w| self.windows[w].layer == Layer::Spare);
        let over: Vec<(WindowId, Geometry)> = others
            .into_iter()
            .filter(|w| !self.is_on_top(*w))
            .filter_map(|w| match self.windows[&w].mode {
                Mode::Snapped { zone } => Some((w, zone.geometry(area, 0))),
                _ => None,
            })
            .filter(|(_, zone)| zone.overlaps(tile))
            .collect();
        // Every zone is made of quarters, so the tile is hidden when each
        // quarter it reaches into is under one of them.
        let hidden = Self::quarters()
            .map(|quarter| quarter.geometry(area, 0))
            .into_iter()
            .filter(|quarter| quarter.overlaps(tile))
            .all(|quarter| over.iter().any(|(_, zone)| zone.contains_rect(quarter)));
        let snapped = if hidden { over } else { Vec::new() };
        (snapped.into_iter().map(|(w, _)| w).collect(), spare)
    }
}
