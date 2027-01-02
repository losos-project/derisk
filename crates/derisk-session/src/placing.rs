//! Where the compositor puts each window, and how it moves there.

use derisk_actions::action::Action;
use derisk_geom::snap::SnapZone;
use derisk_shell::shell::Mode;
use mcsapi::WindowId;
use mcsapi_compositor::{Edge, Edges, Extent, Motion, Placement, Reserved, WorkspaceInfo};

use super::session::Session;

impl Session {
    pub(super) fn focused(&self) -> Option<WindowId> {
        if self.lock.is_locked() || !self.polkit.is_empty() || self.report.is_some() {
            return None;
        }
        self.shell.focused()
    }

    /// None while locked, which unmaps every client window.
    pub(super) fn placements(&self) -> Vec<Placement> {
        if self.lock.is_locked() {
            return Vec::new();
        }
        self.shell
            .placements()
            .into_iter()
            .map(|p| Placement {
                window: p.window,
                frame: p.frame,
                client: p.client,
                focused: p.focused,
                tiled: tiled_edges(p.mode),
                extent: Self::extent(p.mode),
                motion: self.shown.get(&p.window).map(|s| Motion {
                    shown: s.frame,
                    opacity: s.opacity,
                }),
                keeps_awake: !self.shell.is_untrusted(p.window),
            })
            .collect()
    }

    /// How much of its monitor a window has.
    fn extent(mode: Mode) -> Extent {
        match mode {
            Mode::Fullscreen => Extent::Fullscreen,
            Mode::Snapped {
                zone: SnapZone::Maximize,
            } => Extent::Maximized,
            _ => Extent::Usual,
        }
    }

    pub(super) fn focus(&mut self, window: WindowId) {
        if self.lock.is_locked() {
            return;
        }
        self.dispatch(vec![Action::Focus {
            window: window.get(),
        }]);
    }

    /// The open workspaces, numbered as the shell numbers them, for pagers
    /// such as waybar's.
    pub(super) fn workspaces(&self) -> Vec<WorkspaceInfo> {
        let active = self.shell.active_workspace();
        self.shell
            .workspaces()
            .iter()
            .filter_map(|ws| {
                let n = self.shell.workspace_number(*ws)?;
                let mut info = WorkspaceInfo::new(n.to_string(), n.to_string(), n == active);
                info.urgent = self.shell.workspace_wants_attention(*ws);
                Some(info)
            })
            .collect()
    }

    /// The clock window motion runs on, in milliseconds.
    pub(super) fn motion_now(&self) -> f64 {
        self.motion_ms
    }

    /// How many times as fast as the film everything moves: quicker the
    /// longer the person has used the desktop, unless Settings ›
    /// Appearance turned that off.
    pub(super) fn motion_speed(&self) -> f32 {
        if self.shell.effects.settle_motion {
            self.familiarity.speed()
        } else {
            1.0
        }
    }

    /// Works out where each window is drawn this frame.
    pub(super) fn move_windows(&mut self) {
        self.window_motion.keyboard(self.shell.keyboard_visible());
        self.shown = self.window_motion.update(
            self.motion_now(),
            &self.shell.placements(),
            self.shell.window_ids(),
            self.shell.dragged(),
            self.shell.work_area(),
            self.ui.animates(&self.shell),
        );
    }

    pub(super) fn set_output(&mut self, size: (i32, i32)) {
        self.output = size;
        self.apply_output();
        self.sync_enhanced_assistance();
    }

    pub(super) fn set_reserved(&mut self, reserved: Reserved) {
        self.monitors.reserve(reserved);
        self.apply_output();
    }

    pub(super) fn activate_workspace(&mut self, id: &str) {
        if let Ok(workspace) = id.parse() {
            self.dispatch(vec![Action::SwitchWorkspace { workspace }]);
        }
    }
}

/// Which edges of a window touch a neighbour or the screen edge.
fn tiled_edges(mode: Mode) -> Edges {
    let edges = |across, down| Edges::NONE.with(across).with(down);
    let [left, right] = [Edge::Left, Edge::Right];
    let [top, bottom] = [Edge::Top, Edge::Bottom];
    match mode {
        Mode::Tiled => Edges::ALL,
        Mode::Floating { .. } | Mode::Fullscreen => Edges::NONE,
        Mode::Snapped { zone } => match zone {
            SnapZone::Left => edges(left, top).with(bottom),
            SnapZone::Right => edges(right, top).with(bottom),
            SnapZone::TopLeft => edges(left, top),
            SnapZone::TopRight => edges(right, top),
            SnapZone::BottomLeft => edges(left, bottom),
            SnapZone::BottomRight => edges(right, bottom),
            SnapZone::Maximize => Edges::NONE,
        },
    }
}
