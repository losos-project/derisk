//! Which workspace each monitor shows when monitors come and go.

use mcsapi::WorkspaceId;

use super::{Guest, Monitor, Showing};
use crate::shell::Shell;

impl Shell {
    /// Updates the monitors, the main one first, which `touch` says is a
    /// touchscreen. One that is new shows the workspace it had last, or
    /// another that is not showing. The windows of one that is gone stay on
    /// their workspace, and the one in use comes to the main monitor, as
    /// does one without windows when another monitor becomes the main one.
    pub fn set_monitors(&mut self, monitors: Vec<Monitor>, touch: bool) {
        let Some(main) = monitors.first().map(|m| m.area) else {
            return;
        };
        let before = self.monitors.clone();
        for gone in &before {
            let name = gone.monitor.name.clone();
            let guest = gone.guest.filter(|g| g.workspace == gone.workspace);
            let own = guest.map_or(gone.workspace, |guest| guest.instead_of);
            self.last_shown.insert(name, own);
        }
        let was_main = before.first().map(|s| s.monitor.name());
        let same_main = was_main == monitors.first().map(Monitor::name);
        self.adapt(main, touch);
        let workspaces = self.workspaces_for(&monitors, &before);
        self.monitors.clear();
        for (monitor, workspace) in monitors.into_iter().zip(workspaces) {
            let same = before.iter().find(|b| b.monitor.name == monitor.name);
            let guest = same.and_then(|b| b.guest);
            self.monitors.push(Showing {
                monitor,
                workspace,
                guest: guest.filter(|guest| guest.workspace == workspace),
            });
        }
        if same_main {
            self.keep_in_sight();
        } else {
            self.use_main();
        }
        for workspace in self.open.clone() {
            let on = self.monitors.iter().find(|s| s.workspace == workspace);
            let area = on.map_or(main, Showing::area);
            self.lay_out(workspace, area);
        }
        self.drag = None;
        self.snap_assist = None;
        self.prune_workspaces();
    }

    /// The workspaces for `monitors`, in their order: what each had last,
    /// then what was in that place `before`, then any other.
    fn workspaces_for(&mut self, monitors: &[Monitor], before: &[Showing]) -> Vec<WorkspaceId> {
        let mut taken: Vec<WorkspaceId> = Vec::new();
        let mut found = Vec::new();
        for monitor in monitors {
            let last = self.last_shown.get(&monitor.name).copied();
            let last = last.filter(|w| self.open.contains(w) && !taken.contains(w));
            taken.extend(last);
            found.push(last);
        }
        for (i, workspace) in found.iter_mut().enumerate() {
            if workspace.is_none() {
                // The first ever shown is the one there has been from the start.
                let there = before.get(i).map(|s| s.workspace);
                let there = there.filter(|w| self.open.contains(w) && !taken.contains(w));
                *workspace = there.or_else(|| self.another(&taken));
                taken.extend(*workspace);
            }
        }
        found.into_iter().map_while(|workspace| workspace).collect()
    }

    /// A workspace to show on one more monitor: a new one, or when there
    /// cannot be more, one that is not `taken`.
    fn another(&mut self, taken: &[WorkspaceId]) -> Option<WorkspaceId> {
        let new = self.open.len() as u64 + 1;
        self.workspace(new).ok().or_else(|| {
            let mut open = self.open.iter().copied();
            open.find(|w| !taken.contains(w))
        })
    }

    /// Uses the main monitor from now on, unless a window is in use.
    fn use_main(&mut self) {
        if self.windows_on(self.desktop.active().id()).is_empty() {
            let first = self.monitors[0].workspace;
            self.desktop.switch_to(first).expect("existing workspace");
        } else {
            self.keep_in_sight();
        }
    }

    /// Has the main monitor show the active workspace when no monitor does,
    /// so that the window in use stays in sight.
    fn keep_in_sight(&mut self) {
        let active = self.desktop.active().id();
        if self.is_shown(active) {
            return;
        }
        if self.windows_on(active).is_empty() {
            self.use_main();
            return;
        }
        let main = &mut self.monitors[0];
        main.guest = Some(Guest {
            workspace: active,
            instead_of: main.workspace,
        });
        main.workspace = active;
    }
}
