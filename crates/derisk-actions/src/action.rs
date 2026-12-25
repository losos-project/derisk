//! The single command vocabulary shared by keybindings, menus, the overview,
//! the built-in assistant, and external agents.

use serde::{Deserialize, Serialize};

use crate::systemd::SessionOp;
use derisk_geom::snap::{Direction, SnapZone};

mod describe;
mod effect;
pub use effect::Effect;

/// Window arrangement for a workspace's tiled windows.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayoutKind {
    /// Successive alternating splits forming a spiral.
    Spiral,
    /// Main window left, others stacked right.
    Tall,
    /// One window at a time.
    Monocle,
}

/// Something the shell can do. `window: None` targets the focused window.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Action {
    /// Start an application (performed by the host).
    Launch {
        /// App ID or command name.
        app: String,
    },
    /// Run one of an app's desktop actions (performed by the host), such as
    /// Firefox's `new-private-window`.
    LaunchAction {
        /// Desktop file ID (`firefox.desktop`) or core app ID.
        app: String,
        /// Action ID from the app's `.desktop` file.
        id: String,
    },
    /// Start an app on a file or folder (performed by the host): the Text
    /// Editor on a document, Files on a folder.
    OpenIn {
        /// Core app ID or desktop file ID.
        app: String,
        /// The file or folder, absolute.
        path: std::path::PathBuf,
    },
    /// Ask a window to close (performed by the host).
    Close {
        /// Target window.
        #[serde(default)]
        window: Option<u64>,
    },
    /// Focus and raise a window, switching workspace if needed.
    Focus {
        /// Target window.
        window: u64,
    },
    /// Focus the next window on the active workspace.
    FocusNext,
    /// Focus the previous window on the active workspace.
    FocusPrevious,
    /// Make the focused window the main tile.
    Promote,
    /// Snap a window into a zone.
    Snap {
        /// Target window.
        #[serde(default)]
        window: Option<u64>,
        /// Zone.
        zone: SnapZone,
    },
    /// Windows-style Super+arrow.
    Nudge {
        /// Target window.
        #[serde(default)]
        window: Option<u64>,
        /// Arrow.
        direction: Direction,
    },
    /// Return a window to automatic tiling.
    Tile {
        /// Target window.
        #[serde(default)]
        window: Option<u64>,
    },
    /// Let a window float freely.
    Float {
        /// Target window.
        #[serde(default)]
        window: Option<u64>,
    },
    /// Maximize, or restore a maximized window.
    ToggleMaximize {
        /// Target window.
        #[serde(default)]
        window: Option<u64>,
    },
    /// Keep a window above every window that is not kept on top, even
    /// while another has the keyboard: `on` sets it, and without it the
    /// window's setting flips. Refused for a window from an untrusted
    /// machine ([`derisk_machines::Label::is_untrusted`]).
    KeepOnTop {
        /// Target window.
        #[serde(default)]
        window: Option<u64>,
        /// Kept on top or not; flipped when absent.
        #[serde(default)]
        on: Option<bool>,
    },
    /// Hide a window until restored.
    Minimize {
        /// Target window.
        #[serde(default)]
        window: Option<u64>,
    },
    /// Show a minimized window again and focus it.
    Restore {
        /// Target window.
        window: u64,
    },
    /// Activate a workspace.
    SwitchWorkspace {
        /// Workspace number (1-based).
        workspace: u64,
    },
    /// Send a window to a workspace.
    MoveToWorkspace {
        /// Target window.
        #[serde(default)]
        window: Option<u64>,
        /// Workspace number (1-based).
        workspace: u64,
    },
    /// Change the active workspace's layout.
    SetLayout {
        /// Layout.
        layout: LayoutKind,
    },
    /// Show, hide (`Some`) or toggle (`None`) the overview.
    Overview {
        /// Desired visibility.
        #[serde(default)]
        visible: Option<bool>,
    },
    /// Show, hide (`Some`) or toggle (`None`) the command palette.
    Palette {
        /// Desired visibility.
        #[serde(default)]
        visible: Option<bool>,
    },
    /// Show, hide (`Some`) or toggle (`None`) the list of keyboard
    /// shortcuts.
    ShortcutHelp {
        /// Desired visibility.
        #[serde(default)]
        visible: Option<bool>,
    },
    /// Show, hide (`Some`) or toggle (`None`) the tour of the desktop that
    /// the first login starts with.
    Tutorial {
        /// Desired visibility.
        #[serde(default)]
        visible: Option<bool>,
    },
    /// Minimize every window on the workspace to show the desktop, or,
    /// when the desktop is showing that way, bring those windows back.
    ShowDesktop,
    /// Go to the workspace `by` places along, opening a new one past the
    /// last; `carry_window` takes the focused window there too.
    StepWorkspace {
        /// How many workspaces along: negative goes back.
        by: i64,
        /// Move the focused window along.
        #[serde(default)]
        carry_window: bool,
    },
    /// Save a picture of the screen to the Pictures folder (performed by
    /// the host).
    Screenshot,
    /// Ask on screen whether to log out, restart or power off, as an
    /// agent's request does: only the person can accept. What the session
    /// keys use, so one stray key never ends the session.
    ConfirmSession {
        /// Operation.
        op: SessionOp,
    },
    /// Show, hide (`Some`) or toggle (`None`) the on-screen keyboard.
    Keyboard {
        /// Desired visibility.
        #[serde(default)]
        visible: Option<bool>,
    },
    /// Open a file or folder with its default application.
    ///
    /// Only absolute paths to existing, non-executable files and folders are
    /// accepted, so this cannot be used to run programs.
    Open {
        /// Absolute path.
        path: String,
    },
    /// Search the web for `query` with the search engine chosen in
    /// Settings, in the default browser. The engine decides the URL and the
    /// query only fills in its query string, so this opens nothing but a
    /// results page.
    SearchWeb {
        /// What to search for.
        query: String,
    },
    /// Open a web address in the default browser. Only `https://` and
    /// `http://` URLs are accepted, so this opens nothing but a page.
    OpenUrl {
        /// The address.
        url: String,
    },
    /// Hand a command from a palette row to the program that registered
    /// the row's data (`register_palette`), such as "switch to this tab" to
    /// a browser. The program decides what it means.
    PaletteCommand {
        /// The registered source, such as `danube`.
        source: String,
        /// The command, as the source documents it.
        command: serde_json::Value,
    },
    /// Hand a request the built-in assistant can't follow to the Agent
    /// (`derisk-agent`), which runs it through the agent CLI set up there.
    /// It opens in a new chat for the person to send, so nothing runs on an
    /// agent's say-so, and that agent drives the desktop through
    /// `derisk mcp`.
    AskAgent {
        /// The request, as typed.
        text: String,
    },
    /// Choose a global-menu item.
    ActivateMenu {
        /// Window owning the menu.
        #[serde(default)]
        window: Option<u64>,
        /// Item ID.
        item: String,
    },
    /// Lock, suspend, log out, reboot or power off through logind/systemd.
    Session {
        /// Operation.
        op: SessionOp,
        /// Destructive operations (log out, reboot, power off) are refused
        /// unless the user explicitly confirmed them.
        #[serde(default)]
        confirmed: bool,
    },
    /// Activate a tray item, or one of its menu entries.
    ActivateTray {
        /// Tray item ID.
        id: String,
        /// Menu item ID; `None` for a plain click.
        #[serde(default)]
        item: Option<String>,
    },
    /// Press a button on a custom overview widget.
    ActivateWidget {
        /// Widget ID.
        id: String,
        /// The button's item.
        item: String,
    },
    /// Restart a failed user unit.
    RestartUnit {
        /// Unit name.
        unit: String,
    },
    /// Clear a user unit's failed state.
    ResetFailed {
        /// Unit name.
        unit: String,
    },
    /// Offer to report a failed user unit as an issue (performed by the
    /// host, through [`crate::report`]).
    ReportUnit {
        /// Unit name.
        unit: String,
    },
    /// Offer to report that a window stopped responding.
    ReportWindow {
        /// Target window.
        #[serde(default)]
        window: Option<u64>,
    },
    /// Offer to report that an app's action never finished: a Settings
    /// page still busy long after it should be done, say.
    ReportStuck {
        /// The app's ID.
        app: String,
        /// The action, as the app labels it.
        label: String,
        /// How long it has been running.
        seconds: u64,
        /// The process doing it, whose journal goes with the report.
        #[serde(default)]
        pid: Option<u32>,
    },
    /// Answer the on-screen confirmation of a session operation an agent
    /// or injected input asked for (`derisk_shell::shell::Shell::pending_confirmation`).
    /// Accepting only works from real input.
    Confirm {
        /// Go ahead, or cancel.
        accept: bool,
    },
}
