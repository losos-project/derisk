//! The Store's global menu, registered with derisk's agent socket.
//!
//! This module knows nothing about Tauri: [`start`] opens the socket on a
//! thread of its own, registers the menus the caller sends it, and hands
//! each chosen item back to a callback.

use std::{
    io::{self, BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};

/// The app ID whose window owns the Store's menu.
const APP_ID: &str = "org.derisk.store";
/// How often the window's ID is looked for, and how long for.
const POLL: Duration = Duration::from_millis(500);
const TIMEOUT: Duration = Duration::from_secs(10);

/// One item in the Store's global menu.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MenuItem {
    /// Open the Explore page.
    Explore,
    /// Open the installed apps.
    Installed,
    /// Open a category by its stable ID.
    Category(String),
    /// Go back one page.
    Back,
    /// Open the unified search.
    Find,
    /// Fetch the catalogue again.
    Refresh,
    /// Update every app with a waiting update.
    UpdateAll,
}

/// The item `id` names, or `None` when it is not one of the Store's.
pub fn parse_item(id: &str) -> Option<MenuItem> {
    Some(match id {
        "go:explore" => MenuItem::Explore,
        "go:installed" => MenuItem::Installed,
        "back" => MenuItem::Back,
        "find" => MenuItem::Find,
        "refresh" => MenuItem::Refresh,
        "update-all" => MenuItem::UpdateAll,
        _ => {
            let category = id.strip_prefix("go:category:")?;
            if category.is_empty() {
                return None;
            }
            MenuItem::Category(category.to_owned())
        }
    })
}

/// A menu in derisk's top bar.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Menu {
    /// Its title, such as `Go`.
    pub title: String,
    /// Its items.
    pub entries: Vec<MenuEntry>,
}

/// One entry in a [`Menu`].
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct MenuEntry {
    /// Its kind, `item` for an ordinary entry.
    pub kind: &'static str,
    /// The ID the agent sends back when it is chosen.
    pub id: String,
    /// What the menu shows.
    pub label: String,
}

impl MenuEntry {
    /// An ordinary item with `id` and `label`.
    pub fn item(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            kind: "item",
            id: id.into(),
            label: label.into(),
        }
    }
}

/// A handle for sending the current menus to the menu thread.
#[derive(Clone)]
pub struct Handle {
    tx: Arc<Mutex<Sender<Vec<Menu>>>>,
}

impl Handle {
    /// Replaces the registered menus with `menus`.
    pub fn register(&self, menus: Vec<Menu>) {
        match self.tx.lock() {
            Ok(tx) => {
                if tx.send(menus).is_err() {
                    tracing::debug!("the store's menu thread has stopped");
                }
            }
            Err(error) => tracing::warn!(%error, "the store's menu channel is poisoned"),
        }
    }
}

/// Starts the menu thread, calling `on_item` for each item chosen there.
pub fn start(on_item: impl FnMut(MenuItem) + Send + 'static) -> Handle {
    let (tx, rx) = mpsc::channel();
    let mut on_item = on_item;
    let spawned = thread::Builder::new()
        .name("derisk-tauri-menu".into())
        .spawn(move || run(&rx, &mut on_item));
    if let Err(error) = spawned {
        tracing::error!(%error, "cannot start the store's menu thread");
    }
    Handle {
        tx: Arc::new(Mutex::new(tx)),
    }
}

/// The socket the session serves the agent protocol on.
fn socket_path() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(|dir| PathBuf::from(dir).join("derisk").join("agent.sock"))
}

/// Connects, finds the Store's window, then registers menus and reads picks.
fn run(rx: &Receiver<Vec<Menu>>, on_item: &mut impl FnMut(MenuItem)) {
    let Some(path) = socket_path() else {
        tracing::debug!("no XDG_RUNTIME_DIR; the store has no global menu");
        return;
    };
    let mut writer = match UnixStream::connect(&path) {
        Ok(stream) => stream,
        Err(error) => {
            tracing::debug!(%error, path = %path.display(), "the agent socket is not there");
            return;
        }
    };
    let reader = match writer.try_clone() {
        Ok(stream) => stream,
        Err(error) => {
            tracing::warn!(%error, "cannot share the agent socket");
            return;
        }
    };
    if let Err(error) = reader.set_read_timeout(Some(POLL)) {
        tracing::warn!(%error, "cannot set the agent socket's read timeout");
        return;
    }
    let mut reader = BufReader::new(reader);
    let mut menus = None;
    let Some(window) = find_window(&mut writer, &mut reader, rx, &mut menus) else {
        tracing::debug!("the store's window did not appear in the agent's state");
        return;
    };
    let mut registered = false;
    loop {
        let mut changed = false;
        while let Ok(next) = rx.try_recv() {
            menus = Some(next);
            changed = true;
        }
        if let Some(current) = &menus {
            if changed || !registered {
                if let Err(error) = register(&mut writer, window, current) {
                    tracing::warn!(%error, "cannot register the store's menus");
                    return;
                }
                registered = true;
            }
        }
        if !registered {
            thread::sleep(Duration::from_millis(100));
            continue;
        }
        match read_line(&mut reader) {
            Ok(Line::Received(line)) => dispatch(&line, on_item),
            Ok(Line::TimedOut) => {}
            Ok(Line::Closed) => return,
            Err(error) => {
                tracing::warn!(%error, "cannot read from the agent socket");
                return;
            }
        }
    }
}

/// Polls `state` until the newest window whose app ID is the Store's appears.
fn find_window(
    writer: &mut UnixStream,
    reader: &mut BufReader<UnixStream>,
    rx: &Receiver<Vec<Menu>>,
    menus: &mut Option<Vec<Menu>>,
) -> Option<u64> {
    let deadline = Instant::now() + TIMEOUT;
    loop {
        while let Ok(next) = rx.try_recv() {
            *menus = Some(next);
        }
        let attempt = Instant::now();
        if let Err(error) = send(writer, &StateRequest { method: "state" }) {
            tracing::warn!(%error, "cannot ask the agent for its state");
            return None;
        }
        match read_line(reader) {
            Ok(Line::Received(line)) => {
                if let Some(window) = store_window(&line) {
                    return Some(window);
                }
            }
            Ok(Line::TimedOut) => {}
            Ok(Line::Closed) => return None,
            Err(error) => {
                tracing::warn!(%error, "cannot read the agent's state");
                return None;
            }
        }
        if Instant::now() >= deadline {
            return None;
        }
        let pause = POLL.saturating_sub(attempt.elapsed());
        if !pause.is_zero() {
            thread::sleep(pause);
        }
    }
}

/// Sends the Store's menus for `window` to the agent.
fn register(writer: &mut UnixStream, window: u64, menus: &[Menu]) -> io::Result<()> {
    send(
        writer,
        &RegisterRequest {
            method: "register_menu",
            window,
            menus,
        },
    )
}

/// The newest window in a `state` response whose app ID is the Store's.
fn store_window(line: &str) -> Option<u64> {
    let response: StateResponse = serde_json::from_str(line).ok()?;
    let windows = response
        .result
        .and_then(|result| result.windows)
        .or(response.windows)?;
    windows
        .into_iter()
        .filter(|window| window.app_id.as_deref() == Some(APP_ID))
        .map(|window| window.id)
        .max()
}

/// Calls `on_item` for a menu pick, ignoring any other line.
fn dispatch(line: &str, on_item: &mut impl FnMut(MenuItem)) {
    let event: AgentEvent = match serde_json::from_str(line) {
        Ok(event) => event,
        Err(error) => {
            tracing::warn!(%error, line = line.trim(), "cannot read a line from the agent");
            return;
        }
    };
    if event.event.as_deref() != Some("menu") {
        return;
    }
    let Some(item) = event.item.as_deref() else {
        tracing::warn!("a menu event named no item");
        return;
    };
    match parse_item(item) {
        Some(item) => on_item(item),
        None => tracing::warn!(%item, "the agent sent an unknown menu item"),
    }
}

/// One line read from the agent, or why there is none.
enum Line {
    /// A complete line, with its newline.
    Received(String),
    /// The read timed out; there may be more later.
    TimedOut,
    /// The agent closed the connection.
    Closed,
}

/// Reads one line from `reader`, treating its timeout as an ordinary pause.
fn read_line(reader: &mut BufReader<UnixStream>) -> io::Result<Line> {
    let mut line = String::new();
    match reader.read_line(&mut line) {
        Ok(0) => Ok(Line::Closed),
        Ok(_) => Ok(Line::Received(line)),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
            ) =>
        {
            Ok(Line::TimedOut)
        }
        Err(error) => Err(error),
    }
}

/// Writes `value` as one JSON line to the agent.
fn send<T: Serialize>(writer: &mut UnixStream, value: &T) -> io::Result<()> {
    let mut line = serde_json::to_vec(value).map_err(|error| io::Error::other(error))?;
    line.push(b'\n');
    writer.write_all(&line)?;
    writer.flush()
}

/// A request for the agent's state.
#[derive(Serialize)]
struct StateRequest<'a> {
    method: &'a str,
}

/// A request that gives a window its menus.
#[derive(Serialize)]
struct RegisterRequest<'a> {
    method: &'a str,
    window: u64,
    menus: &'a [Menu],
}

/// What the agent says about the session's windows.
#[derive(Deserialize)]
struct StateResponse {
    #[serde(default)]
    result: Option<StateResult>,
    #[serde(default)]
    windows: Option<Vec<Window>>,
}

/// The `result` of a `state` response.
#[derive(Deserialize)]
struct StateResult {
    #[serde(default)]
    windows: Option<Vec<Window>>,
}

/// One window in the agent's state.
#[derive(Deserialize)]
struct Window {
    id: u64,
    #[serde(default)]
    app_id: Option<String>,
}

/// One line from the agent that may be a menu pick.
#[derive(Deserialize)]
struct AgentEvent {
    #[serde(default)]
    event: Option<String>,
    #[serde(default)]
    item: Option<String>,
}
