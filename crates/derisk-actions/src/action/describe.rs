//! What an action says about itself: its label, and whether it waits for a
//! launched window.

use super::Action;
use derisk_geom::snap::SnapZone;

impl Action {
    /// A short human description, for the palette's agent conversation.
    #[must_use]
    pub fn label(&self) -> String {
        let which = |window: &Option<u64>| match window {
            Some(w) => format!("window {w}"),
            None => "the window".to_owned(),
        };
        let zone = |z: SnapZone| match z {
            SnapZone::Left => "left",
            SnapZone::Right => "right",
            SnapZone::TopLeft => "top left",
            SnapZone::TopRight => "top right",
            SnapZone::BottomLeft => "bottom left",
            SnapZone::BottomRight => "bottom right",
            SnapZone::Maximize => "full screen",
        };
        match self {
            Self::Launch { app } => format!("Open {app}"),
            Self::LaunchAction { app, id } => format!("Run {app} action {id}"),
            Self::OpenIn { app, path } => format!("Open {} in {app}", path.display()),
            Self::Close { window } => format!("Close {}", which(window)),
            Self::Focus { window } => format!("Focus window {window}"),
            Self::FocusNext => "Focus the next window".into(),
            Self::FocusPrevious => "Focus the previous window".into(),
            Self::Promote => "Make the window the main tile".into(),
            Self::Snap { window, zone: z } => format!("Snap {} {}", which(window), zone(*z)),
            Self::Nudge { window, direction } => {
                format!(
                    "Nudge {} {}",
                    which(window),
                    format!("{direction:?}").to_lowercase()
                )
            }
            Self::Tile { window } => format!("Tile {}", which(window)),
            Self::Float { window } => format!("Float {}", which(window)),
            Self::ToggleMaximize { window } => format!("Maximize or restore {}", which(window)),
            Self::KeepOnTop { window, on } => match on {
                Some(true) => format!("Keep {} on top", which(window)),
                Some(false) => format!("Stop keeping {} on top", which(window)),
                None => format!("Keep {} on top, or stop", which(window)),
            },
            Self::Minimize { window } => format!("Minimize {}", which(window)),
            Self::Restore { window } => format!("Restore window {window}"),
            Self::SwitchWorkspace { workspace } => format!("Go to workspace {workspace}"),
            Self::MoveToWorkspace { window, workspace } => {
                format!("Move {} to workspace {workspace}", which(window))
            }
            Self::SetLayout { layout } => {
                format!("Use the {} layout", format!("{layout:?}").to_lowercase())
            }
            Self::Overview {
                visible: Some(true),
            } => "Show the overview".into(),
            Self::Overview {
                visible: Some(false),
            } => "Hide the overview".into(),
            Self::Overview { visible: None } => "Toggle the overview".into(),
            Self::Palette { .. } => "Toggle the command palette".into(),
            Self::ShortcutHelp { .. } => "Show the keyboard shortcuts".into(),
            Self::ShowDesktop => "Show the desktop".into(),
            Self::Tutorial { .. } => "Take the tour of the desktop".into(),
            Self::StepWorkspace { by, carry_window } => format!(
                "{} {} workspace",
                if *carry_window {
                    "Take the window to the"
                } else {
                    "Go to the"
                },
                if *by < 0 { "previous" } else { "next" }
            ),
            Self::Screenshot => "Take a screenshot".into(),
            Self::ConfirmSession { op } => format!("Ask before {op:?}"),
            Self::Keyboard {
                visible: Some(true),
            } => "Show the on-screen keyboard".into(),
            Self::Keyboard {
                visible: Some(false),
            } => "Hide the on-screen keyboard".into(),
            Self::Keyboard { visible: None } => "Toggle the on-screen keyboard".into(),
            Self::Open { path } => format!("Open {path}"),
            Self::SearchWeb { query } => format!("Search the web for {query}"),
            Self::OpenUrl { url } => format!("Open {url}"),
            Self::PaletteCommand { source, command } => format!("Tell {source}: {command}"),
            Self::AskAgent { text } => format!("Ask the agent: {text}"),
            Self::ActivateMenu { item, .. } => format!("Choose menu item {item}"),
            Self::Session { op, .. } => format!("{op:?}"),
            Self::ActivateTray { id, .. } => format!("Activate tray item {id}"),
            Self::ActivateWidget { id, item } => format!("Press {item} on widget {id}"),
            Self::RestartUnit { unit } => format!("Restart {unit}"),
            Self::ResetFailed { unit } => format!("Dismiss {unit}"),
            Self::ReportUnit { unit } => format!("Report {unit}"),
            Self::ReportWindow { .. } => "Report a window that stopped responding".into(),
            Self::ReportStuck { app, label, .. } => format!("Report {app}: {label}"),
            Self::Confirm { accept: true } => "Confirm".into(),
            Self::Confirm { accept: false } => "Cancel".into(),
        }
    }

    /// Whether this action operates on "the focused window" implicitly, so
    /// after a `Launch` it should wait for the launched app's window.
    #[must_use]
    pub fn targets_new_window(&self) -> bool {
        matches!(
            self,
            Self::Close { window: None }
                | Self::Snap { window: None, .. }
                | Self::Nudge { window: None, .. }
                | Self::Tile { window: None }
                | Self::Float { window: None }
                | Self::ToggleMaximize { window: None }
                | Self::KeepOnTop { window: None, .. }
                | Self::Minimize { window: None }
                | Self::MoveToWorkspace { window: None, .. }
                | Self::Promote
        )
    }
}
