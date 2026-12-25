//! What an agent reads of the desktop.

use serde::Serialize;

use derisk_actions::menu::Menu;
use derisk_geom::geom::Rect;
use derisk_shell::{
    adaptive::FormFactor,
    overview::Battery,
    shell::{Mode, Shell},
};
use derisk_time::Clock;

/// One managed window in a [`State`] snapshot.
#[derive(Clone, Debug, Serialize)]
pub struct WindowState {
    /// ID.
    pub id: u64,
    /// App ID.
    pub app_id: String,
    /// Title.
    pub title: String,
    /// Workspace number.
    pub workspace: u64,
    /// Placement mode.
    #[serde(flatten)]
    pub mode: Mode,
    /// Frame on screen, if visible.
    pub frame: Option<Rect>,
    /// Keyboard focus.
    pub focused: bool,
    /// Minimized.
    pub minimized: bool,
}

/// The shell's own views in a [`State`] snapshot.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Showing {
    /// Overview visibility.
    pub overview: bool,
    /// Whether the command palette is showing.
    pub palette: bool,
}

/// A snapshot of the desktop for agents.
#[derive(Clone, Debug, Serialize)]
pub struct State {
    /// Output bounds.
    pub output: Rect,
    /// Detected form factor.
    pub form_factor: FormFactor,
    /// Active workspace number.
    pub active_workspace: u64,
    /// Open workspace numbers, `1..=n`.
    pub workspaces: Vec<u64>,
    /// All managed windows.
    pub windows: Vec<WindowState>,
    /// Which of the shell's own views are showing.
    #[serde(flatten)]
    pub showing: Showing,
    /// Global menus of the focused window.
    pub menus: Vec<Menu>,
    /// Tray item titles.
    pub tray: Vec<String>,
    /// Suggested apps for this hour.
    pub suggestions: Vec<String>,
    /// Clock.
    pub clock: Clock,
    /// Battery.
    pub battery: Option<Battery>,
    /// Whether low power mode is on (no blur, shadows or animations).
    pub low_power: bool,
    /// Failed systemd user units.
    pub failed_units: Vec<String>,
    /// A session operation waiting for the person to confirm it on screen.
    pub awaiting_confirmation: Option<derisk_actions::systemd::SessionOp>,
    /// Whether problems can be reported as issues (`report_unit`,
    /// `report_window`, `report_stuck`).
    pub can_report: bool,
}

/// Builds a [`State`] snapshot.
#[must_use]
pub fn state(shell: &Shell) -> State {
    let placements = shell.placements();
    let focused = shell.focused();
    let windows = shell
        .workspaces()
        .iter()
        .zip(1..)
        .flat_map(|(ws, n)| shell.windows_on(*ws).into_iter().map(move |w| (n, w)))
        .map(|(ws, w)| {
            let (app_id, title) = shell.window_label(w).unwrap_or_default();
            WindowState {
                id: w.get(),
                app_id: app_id.to_owned(),
                title: title.to_owned(),
                workspace: ws,
                mode: shell.mode(w).unwrap_or(Mode::Tiled),
                frame: placements
                    .iter()
                    .find(|p| p.window == w)
                    .map(|p| p.frame.into()),
                focused: focused == Some(w),
                minimized: shell.is_minimized(w),
            }
        })
        .collect();
    State {
        output: shell.output().into(),
        form_factor: shell.profile().form_factor,
        active_workspace: shell.active_workspace(),
        workspaces: (1..=shell.workspaces().len() as u64).collect(),
        windows,
        showing: Showing {
            overview: shell.overview_visible(),
            palette: shell.palette_visible(),
        },
        menus: shell
            .menus
            .bar(focused.map(mcsapi::WindowId::get))
            .collect(),
        tray: shell.tray.items().map(|i| i.title.clone()).collect(),
        suggestions: shell.habits.suggestions(shell.clock.hour, 5),
        clock: shell.clock,
        battery: shell.battery,
        low_power: shell.look().low_power,
        failed_units: shell.failed_units.clone(),
        awaiting_confirmation: shell.pending_confirmation(),
        can_report: shell.can.report,
    }
}
