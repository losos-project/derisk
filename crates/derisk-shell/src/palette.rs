//! The command palette: one search box for everything derisk can do.
//!
//! Super+Space opens it. Typing searches, in one ranked list:
//!
//! - apps (the core apps and anything installed) and their actions,
//! - open windows on every workspace,
//! - commands for the focused window, including its app's own global-menu
//!   items, so apps get palette commands just by registering menus,
//! - shell commands (overview, layouts, workspaces, moving windows),
//! - session commands (lock, suspend, log out, ...), tray items and failed
//!   user units,
//! - a browser's tabs and extensions, virtual machines and the apps in
//!   them, files by name, files by what is in them (from `derisk-index`,
//!   the user service indexing home), and
//! - for the typed text itself, the assistant, the Agent, an address to
//!   open, a web search and the files on the person's LosOS boxes that
//!   have it (`derisk_services::box_search` in the binary asks them).
//!
//! Every one of those rows comes from a plugin: a WebAssembly component
//! run in a sandbox by `derisk-plugin`, bundled in derisk or installed
//! (see that crate). This module is the core around them. It shows each
//! plugin the parts of the desktop it asked for ([`view`]), keeps their
//! answers until what they read changes ([`Catalog`]), turns the actions in
//! them into [`Action`](derisk_actions::action::Action)s, and ranks the rows for the query.
//!
//! Anything that matches nothing (or reads like a sentence the assistant
//! understands, such as "open firefox and snap it left") goes to the
//! built-in assistant as a natural-language request.
//!
//! A leading character narrows the search: `>` commands only, `@` windows,
//! `/` or `~` files, `?` ask the assistant. Picks are remembered, so things
//! you use often rise to the top, and an empty query lists them first.
//!
//! Rows that belong together, such as the apps of Windows, the pages of
//! Settings or what the session does, are one row that opens them like a
//! submenu ([`Groups`]).
//!
//! This module is UI-free; `derisk_shell_ui::ui` draws it.
//!
//! ```
//! use derisk_geom::geom::rect;
//! use derisk_shell::{palette::{self, History}, shell::Shell};
//!
//! let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
//! shell.map_window("kitty", "~");
//! let entries = palette::entries(&shell, &[], &[]);
//! let hits = palette::search(&entries, "max", &History::default());
//! assert_eq!(entries[hits[0]].title, "Maximize");
//! ```

mod apps;
mod catalog;
mod commands;
mod desk;
mod entry;
mod files;
mod group;
mod history;
mod listing;
mod query;
mod score;
mod sources;

use derisk_words::t;
use std::sync::OnceLock;

pub use apps::{app, desktop_app};
pub use catalog::Catalog;
pub use derisk_plugin::palette::{
    App, AppAction, Category, File, FileMatch, Plugins, Position, View,
};
pub use desk::view;
pub use entry::{Can, Entry};
pub use files::{file, file_match, index_files};
pub use group::{Group, Groups, Owner, Part, Place};
pub use history::History;
pub use listing::{Rows, list};
pub use query::{Scope, prefer_assistant, scope, search};
pub use score::fuzzy;
pub use sources::{Sources, event};

use crate::shell::Shell;
use derisk_actions::assistant;
use derisk_branding::Branding;

/// The assistant as plugins call it: [`assistant::interpret`] with its
/// actions as JSON.
fn interpret(text: &str) -> Result<Vec<String>, String> {
    assistant::interpret(text)
        .map(|actions| {
            actions
                .iter()
                .map(|a| serde_json::to_string(a).unwrap_or_default())
                .collect()
        })
        .map_err(|e| e.to_string())
}

static PLUGINS: OnceLock<Plugins> = OnceLock::new();

/// The palette's plugins: the bundled ones, then the system's, then the
/// person's signed ones (see `derisk-plugin` for where each comes from).
/// Loaded once, on first use; [`preload`] starts that early.
///
/// # Panics
///
/// If the bundled plugins do not load, which is a bug in derisk's build.
pub fn plugins() -> &'static Plugins {
    PLUGINS.get_or_init(|| {
        crate::plugins::with_installed(
            Plugins::bundled(interpret).expect("derisk's bundled palette plugins"),
        )
    })
}

/// Loads [`plugins`] now, so the palette's first opening does not wait for
/// them to compile. For a thread of its own at startup.
pub fn preload() {
    plugins();
}

/// Everything the palette's catalog holds for `shell`, `apps` and `files`,
/// from the loaded [`plugins`], asked afresh.
#[must_use]
pub fn entries(shell: &Shell, apps: &[App], files: &[File]) -> Vec<Entry> {
    Catalog::default()
        .entries(plugins(), &view(shell, apps), files, shell.can)
        .to_vec()
}

/// The rows for typed `query` in `shell`, from the loaded [`plugins`].
#[must_use]
pub fn rows(shell: &Shell, query: &str) -> Rows {
    Catalog::default()
        .rows(plugins(), &view(shell, &[]), query)
        .clone()
}

/// The assistant's row for `text`: what it would do, or why it can't.
#[must_use]
pub fn ask(text: &str) -> Entry {
    let rows = Catalog::default()
        .rows(plugins(), &View::default(), text)
        .clone();
    rows.ask.unwrap_or_else(|| {
        Entry::new(
            Category::Ask,
            "tool-magic",
            t!(
                "Ask %{name}: %{text}",
                name = Branding::system().name(),
                text
            ),
            Vec::new(),
        )
        .detail("No assistant plugin is loaded")
    })
}
