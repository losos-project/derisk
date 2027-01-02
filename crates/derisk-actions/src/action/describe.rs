//! What an action says about itself: its label, and whether it waits for a
//! launched window.

use super::Action;
use derisk_geom::snap::{Direction, SnapZone};
use derisk_words::t;

impl Action {
    /// A short human description, for the palette's agent conversation.
    #[must_use]
    pub fn label(&self) -> String {
        let which = |window: &Option<u64>| Self::which(*window);
        match self {
            Self::Launch { app } => t!("Open %{app}", app),
            Self::LaunchAction { app, id } => t!("Run %{app} action %{id}", app, id),
            Self::OpenIn { app, path } => t!("Open %{path} in %{app}", path = path.display(), app),
            Self::Close { window } => t!("Close %{window}", window = which(window)),
            Self::Focus { window } => t!("Focus window %{window}", window),
            Self::FocusNext => t!("Focus the next window").into(),
            Self::FocusPrevious => t!("Focus the previous window").into(),
            Self::Promote => t!("Make the window the main tile").into(),
            Self::Snap { window, zone } => Self::snapping(&which(window), *zone),
            Self::Nudge { window, direction } => Self::nudging(&which(window), *direction),
            Self::Tile { window } => t!("Tile %{window}", window = which(window)),
            Self::Float { window } => t!("Float %{window}", window = which(window)),
            Self::ToggleMaximize { window } => {
                t!("Maximize or restore %{window}", window = which(window))
            }
            Self::Fullscreen { window, on } => match on {
                Some(true) => t!("Make %{window} fullscreen", window = which(window)),
                Some(false) => t!("Take %{window} out of fullscreen", window = which(window)),
                None => t!("Switch fullscreen for %{window}", window = which(window)),
            },
            Self::KeepOnTop { window, on } => match on {
                Some(true) => t!("Keep %{window} on top", window = which(window)),
                Some(false) => t!("Stop keeping %{window} on top", window = which(window)),
                None => t!("Keep %{window} on top, or stop", window = which(window)),
            },
            Self::Minimize { window } => t!("Minimize %{window}", window = which(window)),
            Self::Restore { window } => t!("Restore window %{window}", window),
            Self::SwitchWorkspace { workspace } => t!("Go to workspace %{workspace}", workspace),
            Self::MoveToWorkspace { window, workspace } => {
                t!(
                    "Move %{window} to workspace %{workspace}",
                    window = which(window),
                    workspace
                )
            }
            Self::SetLayout { layout } => {
                let layout = format!("{layout:?}").to_lowercase();
                t!("Use the %{layout} layout", layout)
            }
            Self::Back => t!("Go back").into(),
            Self::Overview {
                visible: Some(true),
            } => t!("Show the overview").into(),
            Self::Overview {
                visible: Some(false),
            } => t!("Hide the overview").into(),
            Self::Overview { visible: None } => t!("Toggle the overview").into(),
            Self::Palette { .. } => t!("Toggle the command palette").into(),
            Self::ShortcutHelp { .. } => t!("Show the keyboard shortcuts").into(),
            Self::ShowDesktop => t!("Show the desktop").into(),
            Self::Tutorial { .. } => t!("Take the tour of the desktop").into(),
            Self::StepWorkspace { by, carry_window } => match (*carry_window, *by < 0) {
                (true, true) => t!("Take the window to the previous workspace"),
                (true, false) => t!("Take the window to the next workspace"),
                (false, true) => t!("Go to the previous workspace"),
                (false, false) => t!("Go to the next workspace"),
            }
            .into(),
            Self::Screenshot => t!("Take a screenshot").into(),
            Self::ConfirmSession { op } => t!("Ask before %{op}", op = format_args!("{op:?}")),
            Self::Keyboard {
                visible: Some(true),
            } => t!("Show the on-screen keyboard").into(),
            Self::Keyboard {
                visible: Some(false),
            } => t!("Hide the on-screen keyboard").into(),
            Self::Keyboard { visible: None } => t!("Toggle the on-screen keyboard").into(),
            Self::Open { path } => t!("Open %{path}", path),
            Self::SearchWeb { query } => t!("Search the web for %{query}", query),
            Self::OpenUrl { url } => t!("Open %{url}", url),
            Self::PaletteCommand { source, command } => {
                t!("Tell %{source}: %{command}", source, command)
            }
            Self::AskAgent { text } => t!("Ask the agent: %{text}", text),
            Self::ActivateMenu { item, .. } => t!("Choose menu item %{item}", item),
            Self::Session { op, .. } => format!("{op:?}"),
            Self::ActivateTray { id, .. } => t!("Activate tray item %{id}", id),
            Self::ActivateWidget { id, item } => t!("Press %{item} on widget %{id}", item, id),
            Self::RestartUnit { unit } => t!("Restart %{unit}", unit),
            Self::ResetFailed { unit } => t!("Dismiss %{unit}", unit),
            Self::ReportUnit { unit } => t!("Report %{unit}", unit),
            Self::ReportWindow { .. } => t!("Report a window that stopped responding").into(),
            Self::ReportStuck { app, label, .. } => t!("Report %{app}: %{label}", app, label),
            Self::Confirm { accept: true } => t!("Confirm").into(),
            Self::Confirm { accept: false } => t!("Cancel").into(),
        }
    }

    /// The window in a label.
    fn which(window: Option<u64>) -> String {
        match window {
            Some(w) => t!("window %{w}", w),
            None => t!("the window").to_owned(),
        }
    }

    fn snapping(window: &str, zone: SnapZone) -> String {
        match zone {
            SnapZone::Left => t!("Snap %{window} left", window),
            SnapZone::Right => t!("Snap %{window} right", window),
            SnapZone::TopLeft => t!("Snap %{window} top left", window),
            SnapZone::TopRight => t!("Snap %{window} top right", window),
            SnapZone::BottomLeft => t!("Snap %{window} bottom left", window),
            SnapZone::BottomRight => t!("Snap %{window} bottom right", window),
            SnapZone::Maximize => t!("Snap %{window} full screen", window),
        }
    }

    fn nudging(window: &str, direction: Direction) -> String {
        match direction {
            Direction::Left => t!("Nudge %{window} left", window),
            Direction::Right => t!("Nudge %{window} right", window),
            Direction::Up => t!("Nudge %{window} up", window),
            Direction::Down => t!("Nudge %{window} down", window),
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
                | Self::Fullscreen { window: None, .. }
                | Self::KeepOnTop { window: None, .. }
                | Self::Minimize { window: None }
                | Self::MoveToWorkspace { window: None, .. }
                | Self::Promote
        )
    }
}
