//! The work the shell leaves to its host.

use serde::{Deserialize, Serialize};

use crate::systemd::SessionOp;

/// Work the host must perform after the shell handled an action.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "effect", rename_all = "snake_case")]
pub enum Effect {
    /// Spawn an application.
    Launch {
        /// App ID or command name.
        app: String,
    },
    /// Run an app's desktop action.
    LaunchAction {
        /// Desktop file ID or core app ID.
        app: String,
        /// Action ID.
        id: String,
    },
    /// Start an app on a file or folder.
    OpenIn {
        /// Core app ID or desktop file ID.
        app: String,
        /// The file or folder.
        path: std::path::PathBuf,
    },
    /// Send the client a close request (e.g. `xdg_toplevel.close`).
    Close {
        /// Window.
        window: u64,
    },
    /// Go back in the app of a window, which has no menu item for it.
    Back {
        /// Window.
        window: u64,
    },
    /// Capture the screen and save it as a picture.
    Screenshot,
    /// The tour was finished or skipped: remember it, so the next login
    /// goes straight to the desktop.
    TutorialSeen,
    /// Tell the program that registered `source` that one of its palette
    /// rows was picked.
    PaletteCommand {
        /// The registered source.
        source: String,
        /// Its command.
        command: serde_json::Value,
    },
    /// Open a file or folder with its default application (`xdg-open`), or
    /// a web search's results page in the default browser.
    Open {
        /// Absolute path, checked by the shell, or the https URL the chosen
        /// search engine builds.
        path: String,
    },
    /// Forward a global-menu activation to the app (e.g. dbusmenu `Event`).
    MenuActivated {
        /// Window.
        window: u64,
        /// Item ID.
        item: String,
    },
    /// Perform a session operation.
    Session {
        /// Operation.
        op: SessionOp,
    },
    /// Forward a tray activation to its `StatusNotifierItem`.
    TrayActivated {
        /// Tray item ID.
        id: String,
        /// Menu item ID, if a menu entry was chosen.
        item: Option<String>,
    },
    /// Tell a custom widget's owner a button was pressed.
    WidgetActivated {
        /// Widget ID.
        id: String,
        /// The button's item.
        item: String,
    },
    /// Restart a user unit.
    RestartUnit {
        /// Unit name.
        unit: String,
    },
    /// Clear a user unit's failed state.
    ResetFailed {
        /// Unit name.
        unit: String,
    },
    /// Show the report of a problem, for the person to send or not.
    Report {
        /// What went wrong.
        problem: crate::report::Problem,
        /// The window that stopped responding, for the host to add its
        /// process and how long it has been silent.
        #[serde(default)]
        window: Option<u64>,
    },
}
