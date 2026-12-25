//! The accessibility tree, for agents and to them.

use mcsapi::WindowId;
use mcsapi_compositor::{
    a11y::{Snapshot, Subtree},
    accesskit::{self, NodeId},
};
use serde_json::json;

use super::session::Session;
use derisk_services::computer;

/// What an agent asked of the accessibility tree.
pub(super) enum TreeQuery {
    Tree {
        window: Option<u64>,
        redact: bool,
    },
    Find {
        role: Option<String>,
        name: Option<String>,
        window: Option<u64>,
    },
}

impl Session {
    /// Nothing while locked: window titles would show through the lock.
    pub(super) fn access_subtrees(&mut self) -> Vec<Subtree> {
        if self.lock.is_locked() {
            return Vec::new();
        }
        self.registered.values().map(|(_, s)| s.clone()).collect()
    }

    pub(super) fn access_action(
        &mut self,
        window: WindowId,
        node: NodeId,
        action: accesskit::Action,
        value: Option<&str>,
    ) {
        if self.lock.is_locked() {
            return;
        }
        // A node a program registered: tell that program.
        if let Some((conn, _)) = self.registered.get(&window)
            && let Some(events) = self.listeners.get(conn)
        {
            let event = computer::action_event(window, node, action, value);
            let _ = events.send(event.to_string());
        }
    }

    pub(super) fn described(&mut self, request: u64, tree: Snapshot) {
        if let Some(capture) = self.redact_trees.remove(&request) {
            let hints = computer::redaction_hints(&tree, |window| {
                self.shell
                    .window_label(window)
                    .map(|(app_id, _)| app_id.to_owned())
            });
            self.redact_hints.insert(capture, hints);
            return;
        }
        let Some((reply, query)) = self.trees.remove(&request) else {
            return;
        };
        let result = match query {
            TreeQuery::Tree {
                window,
                redact: true,
            } => return self.send_redacted(tree, window, reply),
            TreeQuery::Tree { window, .. } => computer::tree_json(&tree, window),
            TreeQuery::Find { role, name, window } => {
                computer::find_json(&tree, role.as_deref(), name.as_deref(), window)
            }
        };
        let _ = reply.send(json!({"ok": true, "result": result}).to_string());
    }
}
