//! Where each window is drawn.

use std::collections::BTreeSet;

use mcsapi::{Geometry, Layout, WindowId, Workspace, WorkspaceId};

use super::{Shell, window::Mode};
use derisk_geom::geom::{gap_insets, inset_sides, rect};

/// Where a window is drawn this frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WindowPlacement {
    /// The window.
    pub window: WindowId,
    /// Full frame. Windows have no title bar, so it is also the client's,
    /// but for the label around a fullscreen window of an untrusted machine.
    pub frame: Geometry,
    /// Area for the client surface; configure the toplevel to this size.
    pub client: Geometry,
    /// Placement mode.
    pub mode: Mode,
    /// Keyboard focus.
    pub focused: bool,
}

/// Shortest a window gets when it shrinks to clear the on-screen keyboard.
/// One that would end up shorter moves up instead, keeping its size.
const KEYBOARD_MIN_CLIENT: i32 = 160;

impl Shell {
    /// Frames for the workspaces the monitors show, bottom to top, the
    /// active one's last.
    ///
    /// Tiled windows come first (only the topmost in monocle), then snapped and
    /// floating windows in stacking order. Minimized windows are omitted.
    #[must_use]
    pub fn placements(&self) -> Vec<WindowPlacement> {
        let active = self.desktop.active().id();
        let others = self.monitors.iter().map(super::Showing::workspace);
        let others = others.filter(|w| *w != active);
        let mut out: Vec<_> = others.flat_map(|w| self.placements_on(w)).collect();
        out.append(&mut self.arranged());
        let here = self.monitor_in_use() == self.output();
        if let Some(keyboard) = self.keyboard_area().filter(|_| here) {
            for p in out.iter_mut().filter(|p| p.focused) {
                p.frame = clear_of_keyboard(p.frame, keyboard, self.work_area());
                p.client = self.client_in(p.window, p.frame);
            }
        }
        out
    }

    /// Where a workspace's windows sit, bottom to top, as they would if it
    /// were the active one (the overview draws each workspace in
    /// miniature from these). Only the active workspace has a focused
    /// window.
    #[must_use]
    pub fn placements_on(&self, workspace: WorkspaceId) -> Vec<WindowPlacement> {
        if workspace == self.desktop.active().id() {
            return self.arranged();
        }
        self.desktop
            .workspaces()
            .find(|ws| ws.id() == workspace)
            .map_or_default(|ws| self.arranged_on(ws, None))
    }

    /// [`Shell::placements`] as the layout has them, before the focused
    /// window makes room for the on-screen keyboard.
    fn arranged(&self) -> Vec<WindowPlacement> {
        self.arranged_on(self.desktop.active(), self.focused())
    }

    fn arranged_on(&self, ws: &Workspace, focused: Option<WindowId>) -> Vec<WindowPlacement> {
        let members: BTreeSet<WindowId> = ws.windows().collect();
        let area = self.work_area_in(self.area_of(ws.id()));
        let gap = self.profile.gap;
        let filling = self.filling(ws);
        let put_away =
            |w: &WindowId| filling != Some(*w) && self.windows[w].mode == Mode::Fullscreen;
        let visible = |w: &WindowId| !self.is_minimized(*w) && !put_away(w);
        let place = |window: WindowId, frame: Geometry| WindowPlacement {
            window,
            frame,
            client: self.client_in(window, frame),
            mode: self.windows[&window].mode,
            focused: focused == Some(window),
        };

        let tiled: Vec<WindowId> = ws
            .windows()
            .filter(visible)
            // A fullscreen one keeps its tile, so the others keep their size.
            .filter(|w| self.windows[w].usual_mode() == Mode::Tiled)
            .collect();
        let ((area_before, area_after), (tile_before, tile_after)) = gap_insets(gap);
        let tile_area = inset_sides(area, area_before, area_after);
        let topmost_tiled = self.stack.iter().rev().find(|w| tiled.contains(w)).copied();
        let layout = ws.layout();
        let grid: Vec<WindowPlacement> = match layout.arrange(tile_area, tiled.iter().copied()) {
            Ok(placements) if layout != Layout::Monocle && tiled.len() > 1 => placements
                .map(|p| place(p.window, inset_sides(p.geometry, tile_before, tile_after)))
                .collect(),
            // Monocle, a lone tiled window, or too little space to tile: the
            // topmost tiled window fills the work area. Gaps separate tiles
            // from each other, and one tile has nothing to be separated from.
            _ => topmost_tiled.map(|w| place(w, area)).into_iter().collect(),
        };
        // The others go over the tiles in stacking order, except ones that
        // make way for the tile used last.
        let picked = grid.iter().find(|p| Some(p.window) == topmost_tiled);
        let (under, behind) =
            picked.map_or_default(|p| self.making_way(p.window, p.frame, &members, area));
        let loose = |w: WindowId| match self.windows[&w].mode {
            Mode::Tiled => None,
            Mode::Fullscreen => Some(place(w, self.area_of(ws.id()))),
            Mode::Floating { frame } => Some(place(w, frame.into())),
            Mode::Snapped { zone } => Some(place(w, zone.geometry(area, gap))),
        };
        let made_way = |w: &WindowId| under.contains(w) || behind.contains(w);
        let in_grid = grid.iter().filter(|p| Some(p.window) != filling);
        let mut out: Vec<_> = under.iter().filter_map(|w| loose(*w)).collect();
        out.extend(in_grid.filter(|p| Some(*p) != picked));
        out.extend(behind.iter().filter_map(|w| loose(*w)));
        out.extend(picked.filter(|p| Some(p.window) != filling));
        let rest = self.stack.iter().filter(|w| members.contains(w));
        let rest = rest.filter(|w| visible(w) && !made_way(w));
        out.extend(rest.filter_map(|w| loose(*w)));
        // Windows kept on top go above the rest, in the order they are
        // stacked among themselves, so focusing another window raises it
        // only as far as the first of them.
        let (mut kept, rest): (Vec<_>, Vec<_>) =
            out.into_iter().partition(|p| self.is_on_top(p.window));
        let mut out = rest;
        out.append(&mut kept);
        out
    }

    pub(super) fn frame_of(&self, window: WindowId) -> Option<Geometry> {
        self.placements()
            .into_iter()
            .find(|p| p.window == window)
            .map(|p| p.frame)
    }
}

/// `frame` moved out from under the on-screen keyboard at `keyboard`, staying
/// inside `area`: its bottom edge rises to the keyboard's top when enough of
/// it is left, and otherwise the whole window slides up. A frame the
/// keyboard does not cover is returned as it is.
#[must_use]
pub fn clear_of_keyboard(frame: Geometry, keyboard: Geometry, area: Geometry) -> Geometry {
    let top = keyboard.loc.y;
    let overlaps_x = frame.loc.x < keyboard.loc.x + keyboard.size.w
        && keyboard.loc.x < frame.loc.x + frame.size.w;
    if !overlaps_x || frame.loc.y + frame.size.h <= top {
        return frame;
    }
    if top - frame.loc.y >= KEYBOARD_MIN_CLIENT {
        return rect(frame.loc.x, frame.loc.y, frame.size.w, top - frame.loc.y);
    }
    let y = (top - frame.size.h).max(area.loc.y);
    rect(
        frame.loc.x,
        y,
        frame.size.w,
        (top - y).clamp(1, frame.size.h),
    )
}
