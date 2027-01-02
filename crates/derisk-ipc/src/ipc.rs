//! Agent-first control: a JSON-lines protocol for AI agents and scripts.
//!
//! Each request is one JSON object per line; each response is one line:
//!
//! ```text
//! {"method":"state"}
//! {"method":"tools"}
//! {"method":"dispatch","actions":[{"action":"snap","zone":"left"}]}
//! {"method":"ask","text":"open firefox and snap it left"}
//! {"method":"register_menu","window":1,"menus":[...]}
//! {"method":"register_widget","widget":{"id":"weather","title":"Weather","rows":[...]}}
//! {"method":"remove_widget","id":"weather"}
//! {"method":"register_palette","source":"danube","data":{"tabs":[...]}}
//! {"method":"remove_palette","source":"danube"}
//! {"method":"register_indicator","indicator":{"id":"app-updates","label":"Downloading app updates","svg":"<svg ...>","percent":45}}
//! {"method":"remove_indicator","id":"app-updates"}
//! ```
//!
//! `register_palette` hands data to the command palette's plugins: the
//! bundled browser plugin turns Danube's tabs and extensions into palette
//! rows. On a live session the connection owns it and hears of picks from
//! those rows as `{"event":"palette","source":"danube","command":{...}}`.
//!
//! `register_indicator` puts an icon in the top bar for something that is so
//! now ([`derisk_bar::Indicator`]). Registering the same `id` again, with
//! another drawing, other words or another percentage, is how its state
//! changes. It goes when the connection closes.
//!
//! `register_widget` adds a card to the overview, built from text, progress
//! and button rows ([`derisk_shell::widgets`]); on a live session the connection
//! owns it and hears of button presses as
//! `{"event":"widget","id":"weather","item":"refresh"}`.
//!
//! On a live session's socket, `register_menu` makes the connection the
//! owner of that window's menus: a pick from them in the top bar or the
//! command palette, or an agent's `activate_menu`, arrives on it as one line,
//! `{"event":"menu","window":1,"item":"open"}` ([`menu_event`]). Only the
//! owner may register that window's menus again, which replaces them, and
//! closing the connection removes them. Elsewhere `register_menu` has no
//! owner, and picks are only reported as `menu_activated` effects.
//!
//! A live session (`derisk session`) also lets agents see and drive the
//! screen itself ([`LiveRequest`]):
//!
//! ```text
//! {"method":"tree"}                                  accessibility tree
//! {"method":"find","role":"button","name":"save"}    elements by role and name
//! {"method":"act","element":12,"action":"click"}     act on an element
//! {"method":"screenshot"}                            PNG of the screen
//! {"method":"input","events":[{"type":"click","x":40,"y":12}]}
//! {"method":"register_tree","window":3,"nodes":[...]}
//! {"method":"question","question":{"title":"Allow it?"}}
//! {"method":"choose","title":"Share your screen","options":["Monitor: eDP-1"]}
//! {"method":"monitors"}                              the monitors and their modes
//! ```
//!
//! `choose` asks the person to pick one of the options on screen and
//! answers with it, or with an error when they cancel. It is how the
//! screen-cast portal asks which screen or window to share (`derisk
//! choose`), so like the confirmation dialog only the person's own
//! keyboard or pointer can pick; an agent can only cancel.
//!
//! `question` asks the person a yes or no in the same way, with fields and
//! switches if need be ([`derisk_dialogs::Question`]). It is how derisk's
//! portal asks for an app. The answer comes as
//! `{"event":"answer","answer":{"granted":true,...}}`.
//!
//! Actions on registered nodes come back to the connection that registered
//! them as `{"event":"action","window":3,"node":1,"action":"click"}`.
//!
//! Destructive session operations an agent asks for, directly or by
//! clicking and typing, wait for the person to confirm them on screen.
//!
//! Responses are `{"ok":true,"result":...}` or `{"ok":false,"error":"..."}`.
//! Effects in results (`launch`, `close`, `menu_activated`, `session`, ...)
//! must be carried out by the host that owns the shell; see
//! [`derisk_actions::systemd::effect_argv`].

mod app;
pub mod enhanced_assistance;
mod handle;
mod live;
mod socket;
mod state;
mod tools;

use serde::Deserialize;
use serde_json::Value;

use derisk_actions::{action::Action, menu::Menu};
use derisk_bar::Indicator;
use derisk_shell::widgets::CustomWidget;

pub use app::{App, AppRequest};
pub use enhanced_assistance::{LiveRequest, live_request};
pub use handle::{handle_line, menu_event, register_menu};
pub use live::{ElementAction, InputEvent, MouseButton, TreeNode};
pub use socket::{MAX_REQUEST, check_socket_dir, read_request};
pub use state::{State, WindowState, state};
pub use tools::{UNTRUSTED_TEXT, tools};

/// A request from an agent.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "method", rename_all = "snake_case")]
pub enum Request {
    /// Describe the desktop.
    State,
    /// List tools in an MCP-compatible shape.
    Tools,
    /// Apply actions.
    Dispatch {
        /// Actions, applied in order.
        actions: Vec<Action>,
    },
    /// Interpret natural language with the built-in assistant, then apply it.
    Ask {
        /// Request text.
        text: String,
    },
    /// Register global menus for a window. On a live session's socket the
    /// connection then owns them and is told of picks; see [`register_menu`].
    RegisterMenu {
        /// Window.
        window: u64,
        /// Menus.
        menus: Vec<Menu>,
    },
    /// Add or replace a custom overview widget. On a live session's socket
    /// the connection then owns it and is told of button presses.
    RegisterWidget {
        /// The widget.
        widget: CustomWidget,
    },
    /// Remove a custom overview widget.
    RemoveWidget {
        /// Its ID.
        id: String,
    },
    /// Register or replace data for the palette's plugins under `source`,
    /// such as a browser's tabs ([`derisk_shell::palette::Sources`]). On a live
    /// session's socket the connection then owns it, hears of picks from
    /// the rows plugins make of it as `palette` events, and takes it away
    /// when it closes.
    RegisterPalette {
        /// The program's name, such as `danube`.
        source: String,
        /// Its data, in the shape its plugin reads.
        data: Value,
    },
    /// Remove a program's palette data.
    RemovePalette {
        /// Its source name.
        source: String,
    },
    /// Put an icon in the top bar, or change the one with the same `id`. On a
    /// live session it goes when the connection closes.
    RegisterIndicator {
        /// The icon, and what it stands for.
        indicator: Indicator,
    },
    /// Take an icon out of the top bar.
    RemoveIndicator {
        /// Its `id`.
        id: String,
    },
    /// What the top bar shows ([`derisk_bar::Bar`]); the GPUI bar asks.
    Bar {
        /// The tray generation the asker has, so its icons are not sent
        /// again.
        #[serde(default)]
        tray: Option<u64>,
    },
}

impl Request {
    /// Whether `line` only asks what there is, so that answering it
    /// changes nothing on screen.
    #[must_use]
    pub fn only_looks(line: &str) -> bool {
        let request = serde_json::from_str(line);
        matches!(request, Ok(Self::State | Self::Tools | Self::Bar { .. }))
    }
}
