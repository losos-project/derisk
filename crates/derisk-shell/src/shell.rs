//! Shell state on top of mcsapi: tiling plus floating, snapped and minimized
//! windows, Windows-style dragging, and the overview, menu and tray models.

mod apply;
mod dialogs;
mod drag;
mod error;
mod focus;
mod guests;
mod host_work;
mod identity;
mod mapping;
mod next;
mod open;
mod output;
mod overlays;
mod placements;
mod pointer;
mod requests;
mod snapping;
mod trust;
mod window;
mod workspaces;

use std::collections::BTreeMap;

use drag::Drag;
use mcsapi::{Desktop, Geometry, WindowId, WorkspaceId};
use requests::Pending;
use window::WindowInfo;

use crate::{
    adaptive::{Habits, Profile},
    effects::Effects,
    overview::Battery,
    widgets::CustomWidgets,
};
use derisk_actions::{
    conversation::Conversation, menu::GlobalMenu, systemd::SessionOp, tray::Tray,
};
use derisk_desktop::apps::Apps;
use derisk_time::Clock;

pub use drag::{DRAG_THRESHOLD, DropTarget};
pub use error::{Error, Outcome};
pub use open::agent_url;
pub use overlays::KEYBOARD_MAX_WIDTH;
pub use placements::{WindowPlacement, clear_of_keyboard};
pub use pointer::PointerOutcome;
pub use snapping::SnapAssist;
pub use window::{Mode, WindowMachine};
pub use workspaces::MAX_WORKSPACES;

/// The desktop shell state.
#[derive(Debug)]
pub struct Shell {
    desktop: Desktop,
    open: Vec<WorkspaceId>,
    windows: BTreeMap<WindowId, WindowInfo>,
    stack: Vec<WindowId>,
    next_id: u64,
    output: Geometry,
    profile: Profile,
    drag: Option<Drag>,
    /// Super is held: a press anywhere on a window moves it.
    move_modifier: bool,
    overview: bool,
    palette: bool,
    snap_assist: Option<SnapAssist>,
    pending: Vec<Pending>,
    /// Global menus registered by apps.
    pub menus: GlobalMenu,
    /// System tray items.
    pub tray: Tray,
    /// Custom overview widgets registered by programs.
    pub widgets: CustomWidgets,
    /// Data programs registered for the palette's plugins, such as a
    /// browser's tabs.
    pub palette_sources: crate::palette::Sources,
    /// Learned launch habits.
    pub habits: Habits,
    /// Current time, updated by the host.
    pub clock: Clock,
    /// Battery state, updated by the host.
    pub battery: Option<Battery>,
    /// Natural-language requests and their progress (the palette's agent
    /// conversation).
    pub conversation: Conversation,
    /// The language model requests the built-in assistant doesn't follow
    /// go to, by name; `None` when they don't go to one. Set by the host
    /// from Settings › Assistant (`derisk_ipc::model`).
    pub model: Option<String>,
    /// The turn the model is working on, set by the host.
    pub model_running: Option<u64>,
    /// Failed user units, updated by the host (see [`derisk_actions::systemd::failed_units`]).
    pub failed_units: Vec<String>,
    /// Virtual machines that run and the apps opening in them, updated by
    /// the host from libvirt, for the top bar.
    pub machines: crate::bar::Machines,
    /// Whether logind says the machine can hibernate, updated by the host
    /// (see [`derisk_actions::systemd::can_hibernate`]). The palette offers Hibernate only
    /// when it can.
    pub can_hibernate: bool,
    /// Whether problems can be reported from here, updated by the host
    /// (see [`derisk_actions::report::probe`]). The palette offers to report a failed
    /// service only when they can.
    pub can_report: bool,
    /// Effect preferences, updated by the host from the settings file.
    pub effects: Effects,
    /// Whether the on-screen keyboard is showing (see
    /// [`Shell::keyboard_area`]).
    keyboard: bool,
    /// Whether the latest input was injected by an agent or came from an
    /// AT-SPI action, rather than from the keyboard or pointer.
    synthetic_input: bool,
    /// Nesting depth of agent requests being handled ([`Shell::as_agent`]).
    agent_depth: u32,
    /// A destructive session operation waiting for the person to confirm.
    confirmation: Option<SessionOp>,
    /// Whether an agent or injected input asked for [`Shell::confirmation`],
    /// rather than the person's own keys.
    confirmation_from_agent: bool,
    /// Whether the list of keyboard shortcuts is showing.
    shortcut_help: bool,
    /// The tour of the desktop is showing.
    tutorial: bool,
    /// The windows [`ShowDesktop`](derisk_actions::action::Action::ShowDesktop)
    /// minimized, to bring back when it is pressed again; emptied once any
    /// of them is restored another way.
    desktop_shown: Vec<WindowId>,
    /// The gap between tiled windows the person chose in Settings
    /// (`desktop.gaps`), in place of the profile's own; `None` until the
    /// host passes it in.
    gaps: Option<i32>,
    /// Names and icons for app IDs, set by the host from `.desktop` files.
    pub apps: Apps,
    /// Whether the screen is dimmed because nobody used it for a while,
    /// set by the host (see [`derisk_actions::idle`]).
    pub dimmed: bool,
    /// What the privacy display covers because someone else is looking,
    /// set by the host (see [`crate::privacy_display`]).
    pub privacy_cover: Option<crate::privacy_display::Area>,
    /// Whether a visible app keeps the session from going idle (a playing
    /// video), set by the host.
    pub kept_awake: bool,
    /// Whether a panel along the top edge is the top bar, so the shell
    /// draws none and its output already excludes the strip, set by the
    /// host.
    pub external_bar: bool,
}
