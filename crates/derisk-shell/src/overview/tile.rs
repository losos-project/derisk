//! What can be picked on the overview and in Snap Assist, and where it is.

use derisk_words::t;
use mcsapi::{Geometry, WindowId};

use super::{OverviewLayout, fit, grid, inset, row};
use crate::shell::Shell;
use derisk_actions::action::Action;
use derisk_geom::snap::SnapZone;
use derisk_nearest::Nearest;

/// What a tile stands for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    /// A workspace, by its number. One more than there are opens another.
    Workspace(u64),
    /// A window of the current workspace.
    Window(WindowId),
    /// A window Snap Assist offers for the zone.
    Offer(WindowId, SnapZone),
}

/// One of them, where it rests.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tile {
    /// What it stands for.
    pub target: Target,
    /// Its place on the output.
    pub at: Geometry,
}

impl Target {
    /// What picking it does. A window picked on the overview closes that.
    #[must_use]
    pub fn actions(self, shell: &Shell) -> Vec<Action> {
        match self {
            Self::Workspace(workspace) => vec![Action::SwitchWorkspace { workspace }],
            Self::Window(window) => {
                let minimized = shell.is_minimized(window);
                let window = window.get();
                let pick = if minimized {
                    Action::Restore { window }
                } else {
                    Action::Focus { window }
                };
                let visible = Some(false);
                vec![pick, Action::Overview { visible }]
            }
            Self::Offer(window, zone) => vec![Action::Snap {
                window: Some(window.get()),
                zone,
            }],
        }
    }

    /// What a screen reader calls it.
    #[must_use]
    pub fn name(self, shell: &Shell) -> String {
        let title = |window| {
            let (app, title) = shell.window_label(window).unwrap_or_default();
            if title.is_empty() { app } else { title }.to_owned()
        };
        match self {
            Self::Workspace(n) if n > shell.workspaces().len() as u64 => {
                t!("New workspace").to_owned()
            }
            Self::Workspace(n) => t!("Workspace %{n}", n),
            Self::Window(window) => title(window),
            Self::Offer(window, _) => t!("Snap %{window}", window = title(window)),
        }
    }
}

impl Tile {
    /// The overview's: a strip of the workspaces and a slot that opens
    /// another, and under it the current one's windows, minimized ones too.
    #[must_use]
    pub fn overview(shell: &Shell) -> Vec<Self> {
        let layout = OverviewLayout::new(shell.main_work_area());
        let open = shell.workspaces();
        let slots = open.len() + usize::from(shell.can_add_workspace());
        let strip = row(slots, layout.workspaces, 10).into_iter();
        let strip = strip.zip(1..).map(|(at, n)| Self {
            target: Target::Workspace(n),
            at,
        });
        let windows = shell.windows_on(shell.desktop().active().id());
        let placements = shell.placements();
        let cells = grid(windows.len(), layout.windows, 24);
        let windows = windows.iter().zip(cells).map(|(&window, cell)| {
            let placed = placements.iter().find(|p| p.window == window);
            Self {
                target: Target::Window(window),
                at: fit(placed.map_or(cell, |p| p.frame), cell),
            }
        });
        strip.chain(windows).collect()
    }

    /// The windows Snap Assist offers.
    #[must_use]
    pub fn offers(shell: &Shell) -> Vec<Self> {
        let Some(assist) = shell.snap_assist() else {
            return Vec::new();
        };
        let cells = grid(assist.candidates.len(), assist.frame, 16);
        let offers = assist.candidates.iter().zip(cells);
        let offers = offers.map(|(&window, cell)| Self {
            target: Target::Offer(window, assist.zone),
            at: inset(cell, 8),
        });
        offers.collect()
    }

    /// Whether the point is on it.
    #[must_use]
    pub fn has(&self, (x, y): (f32, f32)) -> bool {
        let Geometry { loc, size } = self.at;
        let [left, top, width, height]: [f32; 4] =
            [loc.x, loc.y, size.w, size.h].map(Nearest::nearest);
        (left..left + width).contains(&x) && (top..top + height).contains(&y)
    }
}
