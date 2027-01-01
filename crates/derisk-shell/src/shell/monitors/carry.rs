//! Windows keeping their place as they go from one monitor to another.

use mcsapi::{Geometry, WindowId, WorkspaceId};

use crate::shell::{
    Shell,
    error::Error,
    window::{Mode, WindowInfo},
};
use derisk_geom::geom::rect;

impl Shell {
    /// Moves `window` to another workspace, and where that one is.
    pub(in crate::shell) fn carry(
        &mut self,
        window: WindowId,
        to: WorkspaceId,
    ) -> Result<(), Error> {
        let from = self.workspace_of(window).map(|from| self.area_of(from));
        let area = self.area_of(to);
        self.desktop.move_window(window, to)?;
        if let Some(from) = from.filter(|from| *from != area) {
            let room = self.work_area_in(area);
            self.info_mut(window)?.carry(from, area, room);
        }
        Ok(())
    }

    /// Puts the windows of `workspace` in `area`.
    pub(super) fn lay_out(&mut self, workspace: WorkspaceId, area: Geometry) {
        let from = self.area_of(workspace);
        self.placed.insert(workspace, area);
        if from == area {
            return;
        }
        let room = self.work_area_in(area);
        for window in self.windows_on(workspace) {
            if let Some(info) = self.windows.get_mut(&window) {
                info.carry(from, area, room);
            }
        }
    }
}

impl WindowInfo {
    /// Keeps its place as it goes from the area `from` to `to`, inside
    /// `room`.
    fn carry(&mut self, from: Geometry, to: Geometry, room: Geometry) {
        let by = to.loc - from.loc;
        let moved = |frame: Geometry| {
            let (w, h) = (frame.size.w.min(room.size.w), frame.size.h.min(room.size.h));
            let within = |at: i32, start: i32, free: i32| at.clamp(start, start + free);
            rect(
                within(frame.loc.x + by.x, room.loc.x, room.size.w - w),
                within(frame.loc.y + by.y, room.loc.y, room.size.h - h),
                w,
                h,
            )
        };
        self.restore = self.restore.map(moved);
        for mode in self.before_maximize.iter_mut().chain([&mut self.mode]) {
            if let Mode::Floating { frame } = mode {
                *frame = moved((*frame).into()).into();
            }
        }
    }
}
