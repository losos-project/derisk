//! The monitors, and the workspace each of them shows.
//!
//! The first is the main one, with the top bar and the overview. The one
//! that shows the active workspace is the one in use: new windows and
//! workspaces that are not showing come up there.

use mcsapi::{Geometry, WorkspaceId};

use super::{Shell, error::Error};
use derisk_geom::geom::{Point, contains};

mod arrange;
mod carry;

/// A monitor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Monitor {
    name: String,
    area: Geometry,
}

impl Monitor {
    /// The monitor `name`, which shows `area` of the screen. By its name it
    /// gets the same workspace when it is plugged in again.
    #[must_use]
    pub fn new(name: impl Into<String>, area: Geometry) -> Self {
        Self {
            name: name.into(),
            area,
        }
    }

    pub(super) fn name(&self) -> &str {
        &self.name
    }
}

/// A monitor that is on, and what it shows.
#[derive(Clone, Debug)]
pub(super) struct Showing {
    monitor: Monitor,
    workspace: WorkspaceId,
    guest: Option<Guest>,
}

impl Showing {
    pub(super) fn new(monitor: Monitor, workspace: WorkspaceId) -> Self {
        Self {
            monitor,
            workspace,
            guest: None,
        }
    }

    pub(super) fn monitor(&self) -> &Monitor {
        &self.monitor
    }

    pub(super) fn workspace(&self) -> WorkspaceId {
        self.workspace
    }

    /// What of the screen it shows.
    pub(super) fn area(&self) -> Geometry {
        self.monitor.area
    }
}

/// A workspace that came to the main monitor because its own is gone.
#[derive(Clone, Copy, Debug)]
pub(super) struct Guest {
    workspace: WorkspaceId,
    /// What the main monitor showed, and shows again once that one is back.
    instead_of: WorkspaceId,
}

impl Shell {
    /// Whether a monitor shows `workspace`.
    #[must_use]
    pub fn is_shown(&self, workspace: WorkspaceId) -> bool {
        self.monitors.iter().any(|s| s.workspace == workspace)
    }

    /// What each monitor shows of the screen, the main one first.
    pub fn monitors(&self) -> impl Iterator<Item = Geometry> + '_ {
        self.monitors.iter().map(Showing::area)
    }

    /// The monitor in use.
    fn in_use(&self) -> usize {
        let active = self.desktop.active().id();
        let here = self.monitors.iter().position(|s| s.workspace == active);
        here.unwrap_or(0)
    }

    /// What the monitor in use shows of the screen.
    #[must_use]
    pub fn monitor_in_use(&self) -> Geometry {
        self.monitors[self.in_use()].area()
    }

    /// The number of the monitor `point` is on, the main one's when it is
    /// on none.
    fn monitor_at(&self, point: Point) -> usize {
        let at = self.monitors().position(|area| contains(area, point));
        at.unwrap_or(0)
    }

    /// What the windows on the monitor at `point` have to themselves.
    pub(super) fn work_area_at(&self, point: Point) -> Geometry {
        self.work_area_in(self.monitors[self.monitor_at(point)].area())
    }

    /// What the windows of `workspace` have to themselves.
    #[must_use]
    pub fn work_area_on(&self, workspace: WorkspaceId) -> Geometry {
        self.work_area_in(self.area_of(workspace))
    }

    /// Whether a window at `frame` has all of a monitor that windows get.
    #[must_use]
    pub fn fills_monitor(&self, frame: Geometry) -> bool {
        self.monitors().any(|area| self.work_area_in(area) == frame)
    }

    /// The workspace on the monitor at `point`.
    pub(super) fn workspace_at(&self, point: Point) -> WorkspaceId {
        self.monitors[self.monitor_at(point)].workspace
    }

    /// Where a workspace is, or was last shown.
    pub(super) fn area_of(&self, workspace: WorkspaceId) -> Geometry {
        let placed = self.placed.get(&workspace).copied();
        placed.unwrap_or_else(|| self.output())
    }

    /// Makes `workspace` the active one: on the monitor that shows it, and
    /// otherwise on the one in use.
    pub(super) fn show_workspace(&mut self, workspace: WorkspaceId) -> Result<(), Error> {
        if !self.is_shown(workspace) {
            let here = self.in_use();
            self.monitors[here].workspace = workspace;
            self.lay_out(workspace, self.monitors[here].area());
        }
        self.desktop.switch_to(workspace)?;
        Ok(())
    }
}
