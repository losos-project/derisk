//! Workspaces, which open and close with the windows on them.

use mcsapi::{Desktop, WindowId, WorkspaceId};

use super::{Shell, error::Error};
use derisk_actions::action::Effect;

/// Maximum number of workspaces.
pub const MAX_WORKSPACES: u64 = 9;

impl Shell {
    /// The underlying mcsapi policy (workspaces, focus, layout).
    #[must_use]
    pub fn desktop(&self) -> &Desktop {
        &self.desktop
    }

    /// Open workspaces in display order. Workspace number `n` (as used by
    /// actions, keys and IPC) is the `n`th entry.
    #[must_use]
    pub fn workspaces(&self) -> &[WorkspaceId] {
        &self.open
    }

    /// The 1-based number of an open workspace.
    #[must_use]
    pub fn workspace_number(&self, workspace: WorkspaceId) -> Option<u64> {
        self.open
            .iter()
            .position(|w| *w == workspace)
            .map(|i| i as u64 + 1)
    }

    /// The active workspace's number.
    #[must_use]
    pub fn active_workspace(&self) -> u64 {
        // The active workspace is always open.
        self.workspace_number(self.desktop.active().id())
            .unwrap_or(1)
    }

    /// Whether another workspace can be opened.
    #[must_use]
    pub fn can_add_workspace(&self) -> bool {
        (self.open.len() as u64) < MAX_WORKSPACES
    }

    /// The open workspace numbered `n`, opening a new empty one at the end
    /// when `n` is one past the last.
    pub(super) fn workspace(&mut self, n: u64) -> Result<WorkspaceId, Error> {
        if let Some((_, open)) = (1..).zip(&self.open).find(|(number, _)| *number == n) {
            return Ok(*open);
        }
        if n != self.open.len() as u64 + 1 || !self.can_add_workspace() {
            return Err(Error::UnknownWorkspace(n));
        }
        let id = self
            .desktop
            .workspaces()
            .map(mcsapi::Workspace::id)
            .find(|id| !self.open.contains(id))
            .expect("fewer than MAX_WORKSPACES are open");
        // A reused workspace starts fresh, with the profile's layout.
        let active = self.desktop.active().id();
        self.desktop.switch_to(id).expect("existing workspace");
        self.desktop.set_layout(self.profile.layout);
        self.desktop.switch_to(active).expect("existing workspace");
        self.open.push(id);
        self.placed.insert(id, self.monitor_in_use());
        Ok(id)
    }

    /// Closes empty workspaces that no monitor shows.
    pub(super) fn prune_workspaces(&mut self) {
        let desktop = &self.desktop;
        let shown = &self.monitors;
        self.open.retain(|id| {
            shown.iter().any(|s| s.workspace() == *id)
                || desktop
                    .workspaces()
                    .any(|ws| ws.id() == *id && ws.windows().len() > 0)
        });
    }

    /// [`Action::StepWorkspace`](derisk_actions::action::Action::StepWorkspace).
    pub(super) fn step_workspace(
        &mut self,
        by: i64,
        carry_window: bool,
    ) -> Result<Vec<Effect>, Error> {
        let n = self
            .active_workspace()
            .saturating_add_signed(by)
            .clamp(1, self.open.len() as u64 + 1);
        if carry_window {
            let w = self.target(None)?;
            let ws = self.workspace(n)?;
            self.carry(w, ws)?;
            self.show_workspace(ws)?;
            self.focus(w)?;
        } else {
            // Past the last workspace only a window may open a new
            // one: an empty one would close again at once.
            let n = n.min(self.open.len() as u64);
            let ws = self.workspace(n)?;
            self.show_workspace(ws)?;
        }
        Ok(Vec::new())
    }

    /// Minimizes every visible window on the active workspace, or brings
    /// back the ones it minimized last time if they are all still hidden,
    /// as Windows' Super+D does.
    pub(super) fn show_desktop(&mut self) {
        let members: Vec<WindowId> = self.desktop.active().windows().collect();
        let hidden = !self.desktop_shown.is_empty()
            && self
                .desktop_shown
                .iter()
                .all(|w| members.contains(w) && self.is_minimized(*w))
            && members.iter().all(|w| self.is_minimized(*w));
        if hidden {
            for w in std::mem::take(&mut self.desktop_shown) {
                if let Some(info) = self.windows.get_mut(&w) {
                    info.minimized = false;
                }
            }
            // The window on top before gets the keyboard back.
            if let Some(&top) = self
                .stack
                .iter()
                .rev()
                .find(|w| members.contains(w) && !self.is_minimized(**w))
            {
                let _ = self.focus(top);
            }
            return;
        }
        self.desktop_shown = members
            .into_iter()
            .filter(|w| !self.is_minimized(*w))
            .collect();
        for w in &self.desktop_shown {
            if let Some(info) = self.windows.get_mut(w) {
                info.minimized = true;
            }
        }
        self.focus_visible(true, false);
    }

    /// The workspace containing a window.
    #[must_use]
    pub fn workspace_of(&self, window: WindowId) -> Option<WorkspaceId> {
        self.desktop
            .workspaces()
            .find(|ws| ws.windows().any(|w| w == window))
            .map(mcsapi::Workspace::id)
    }

    /// Windows on a workspace, in tiling order.
    #[must_use]
    pub fn windows_on(&self, workspace: WorkspaceId) -> Vec<WindowId> {
        self.desktop
            .workspaces()
            .find(|ws| ws.id() == workspace)
            .map_or_default(|ws| ws.windows().collect())
    }

    /// Whether a window on `workspace` asks for attention.
    #[must_use]
    pub fn workspace_wants_attention(&self, workspace: WorkspaceId) -> bool {
        self.desktop
            .workspaces()
            .find(|ws| ws.id() == workspace)
            .is_some_and(|ws| {
                ws.windows()
                    .any(|w| self.windows.get(&w).is_some_and(|i| i.attention))
            })
    }
}
