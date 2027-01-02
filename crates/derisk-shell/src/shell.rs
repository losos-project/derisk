//! Shell state on top of mcsapi: tiling plus floating, snapped and minimized
//! windows, Windows-style dragging, and the overview, menu and tray models.

mod apply;
mod back;
mod before;
mod dialogs;
mod dock;
mod drag;
mod edges;
mod error;
mod focus;
mod fullscreen;
mod guests;
mod host_work;
mod identity;
mod mapping;
mod monitors;
mod next;
mod open;
mod output;
mod overlays;
mod placements;
mod pointer;
mod requests;
mod room;
mod snapping;
mod swipe;
mod trust;
mod window;
mod workspaces;

use std::collections::{BTreeMap, BTreeSet};

use drag::Drag;
use mcsapi::{Desktop, Geometry, WindowId, WorkspaceId};
use monitors::Showing;
use overlays::Overlay;
use pointer::Press;
use requests::Pending;
use trust::{Confirmation, InputSource};
use window::WindowInfo;

use crate::{
    adaptive::{Habits, Profile},
    effects::Effects,
    indicators::Indicators,
    overview::Battery,
    palette::Can,
    widgets::CustomWidgets,
};
use derisk_actions::{conversation::Conversation, menu::GlobalMenu, tray::Tray};
use derisk_desktop::apps::Apps;
use derisk_time::Clock;

pub use dock::Dock;
pub use drag::{DRAG_THRESHOLD, DropTarget};
pub use error::{Error, Outcome};
pub use monitors::Monitor;
pub use open::agent_url;
pub use overlays::KEYBOARD_MAX_WIDTH;
pub use placements::{WindowPlacement, clear_of_keyboard};
pub use pointer::PointerOutcome;
pub use snapping::SnapAssist;
pub use swipe::{Edge, Swipe};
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
    /// Those that are on, the main one first; there is always one.
    monitors: Vec<Showing>,
    /// What a monitor that is gone showed last, by its name.
    last_shown: BTreeMap<String, WorkspaceId>,
    /// The part of the screen each workspace is laid out in.
    placed: BTreeMap<WorkspaceId, Geometry>,
    profile: Profile,
    drag: Option<Drag>,
    press: Press,
    /// What is showing over the windows.
    overlays: BTreeSet<Overlay>,
    /// The window whose app's actions are pulled up (see [`Shell::dock`]).
    actions_of: Option<WindowId>,
    swipe: Option<Swipe>,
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
    /// See [`Shell::set_notch`].
    notch: f32,
    /// Failed user units, updated by the host (see [`derisk_actions::systemd::failed_units`]).
    pub failed_units: Vec<String>,
    /// Virtual machines that run and the apps opening in them, updated by
    /// the host from the machines' keeper, for the top bar.
    pub machines: crate::bar::Machines,
    /// What this machine can do that not every one can, updated by the host
    /// (see [`derisk_actions::systemd::can_hibernate`] and
    /// [`derisk_actions::report::probe`]).
    pub can: Can,
    /// Effect preferences, updated by the host from the settings file.
    pub effects: Effects,
    latest_input: InputSource,
    /// Nesting depth of agent requests being handled ([`Shell::as_agent`]).
    agent_depth: u32,
    /// A destructive session operation waiting for the person to confirm.
    confirmation: Option<Confirmation>,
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
    /// The icons for what is so now.
    pub indicators: Indicators,
    /// Whether a panel along the top edge is the top bar, so the shell
    /// draws none and its output already excludes the strip, set by the
    /// host.
    pub external_bar: bool,
}

impl Shell {
    /// Takes the notch's `share` of the display's width as the system found
    /// it out, 0 without one.
    pub const fn set_notch(&mut self, share: f32) {
        self.notch = share;
    }

    /// See [`Shell::set_notch`].
    pub(crate) const fn notch(&self) -> f32 {
        self.notch
    }
}
