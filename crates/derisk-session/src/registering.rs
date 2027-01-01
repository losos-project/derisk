//! What a program registers with the session, and owns while its connection
//! is open.

use std::sync::mpsc;

use derisk_ipc::ipc::{self, TreeNode};
use derisk_services::computer;
use derisk_shell::indicators::Teller;
use mcsapi::WindowId;
use serde_json::{Value, json};

use super::{agent_line::Answer, session::Session};

impl Session {
    /// Handles a request about menus, widgets, palette data or indicators. Here,
    /// unlike in a headless agent, the connection that registers them owns
    /// them, and hears of what is picked from them.
    pub(super) fn register_owned(
        &mut self,
        conn: u64,
        line: &str,
        events: &mpsc::Sender<String>,
    ) -> Option<Answer> {
        let owner = Some(conn);
        let registered = match serde_json::from_str::<ipc::Request>(line).ok()? {
            ipc::Request::RegisterMenu { window, menus } => {
                ipc::register_menu(&mut self.shell, conn, window, menus)
            }
            ipc::Request::RegisterWidget { widget } => {
                let widgets = &mut self.shell.widgets;
                widgets.register(widget, owner).map(|()| Value::Null)
            }
            ipc::Request::RegisterPalette { source, data } => {
                let sources = &mut self.shell.palette_sources;
                sources.register(source, data, owner).map(|()| Value::Null)
            }
            ipc::Request::RemoveWidget { id } => {
                let widgets = &mut self.shell.widgets;
                return Some(widgets.remove(&id, owner).map(|()| Value::Null));
            }
            ipc::Request::RemovePalette { source } => {
                let sources = &mut self.shell.palette_sources;
                return Some(sources.remove(&source, owner).map(|()| Value::Null));
            }
            ipc::Request::RegisterIndicator { indicator } => {
                let indicators = &mut self.shell.indicators;
                let told = indicators.told(Teller::Connection(conn), indicator);
                return Some(told.map(|news| {
                    self.redraw |= news;
                    Value::Null
                }));
            }
            ipc::Request::RemoveIndicator { id } => {
                let indicators = &mut self.shell.indicators;
                self.redraw |= indicators.remove(&Teller::Connection(conn), &id);
                return Some(Ok(Value::Null));
            }
            _ => return None,
        };
        if registered.is_ok() {
            self.listeners.insert(conn, events.clone());
        }
        Some(registered)
    }

    /// Takes the accessibility nodes of a window drawn out of process, which
    /// belong to the connection that registers them first.
    pub(super) fn register_tree(
        &mut self,
        conn: u64,
        window: u64,
        nodes: &[TreeNode],
        events: &mpsc::Sender<String>,
    ) -> Answer {
        let id = WindowId::new(window)
            .filter(|id| self.shell.window_label(*id).is_some())
            .ok_or_else(|| format!("unknown window: {window}"))?;
        if self
            .registered
            .get(&id)
            .is_some_and(|(owner, _)| *owner != conn)
        {
            return Err(format!(
                "another connection registered window {window}'s tree"
            ));
        }
        let subtree = computer::subtree(id, nodes)?;
        self.registered.insert(id, (conn, subtree));
        self.listeners.insert(conn, events.clone());
        Ok(json!({"nodes": nodes.len()}))
    }
}
