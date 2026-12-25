//! Requests on the agent protocol.

use std::sync::mpsc;

use derisk_ipc::ipc::{self, LiveRequest};
use mcsapi::WindowId;
use mcsapi_compositor::Command;
use serde_json::{Value, json};

use super::{access::TreeQuery, dialogs::Choice, session::Session, skydive};
use derisk_services::computer;

impl Session {
    /// Handles one agent request line from connection `conn`; the response
    /// goes to `reply`, now or once the compositor has answered.
    pub(crate) fn agent_line(
        &mut self,
        conn: u64,
        line: &str,
        reply: mpsc::Sender<String>,
        events: &mpsc::Sender<String>,
    ) {
        let respond = |result: std::result::Result<Value, String>| {
            let line = match result {
                Ok(result) => json!({"ok": true, "result": result}),
                Err(error) => json!({"ok": false, "error": error}),
            };
            let _ = reply.send(line.to_string());
        };
        // Here, unlike in a headless agent, the connection that registers a
        // window's menus owns them and hears of picks.
        if let Ok(ipc::Request::RegisterMenu { window, menus }) =
            serde_json::from_str::<ipc::Request>(line)
        {
            let result = ipc::register_menu(&mut self.shell, conn, window, menus);
            if result.is_ok() {
                self.listeners.insert(conn, events.clone());
            }
            return respond(result);
        }
        // Likewise the connection that registers a custom widget owns it.
        match serde_json::from_str::<ipc::Request>(line) {
            Ok(ipc::Request::RegisterWidget { widget }) => {
                let result = self.shell.widgets.register(widget, Some(conn));
                if result.is_ok() {
                    self.listeners.insert(conn, events.clone());
                }
                return respond(result.map(|()| Value::Null));
            }
            Ok(ipc::Request::RemoveWidget { id }) => {
                return respond(
                    self.shell
                        .widgets
                        .remove(&id, Some(conn))
                        .map(|()| Value::Null),
                );
            }
            // And the connection that registers palette data owns it.
            Ok(ipc::Request::RegisterPalette { source, data }) => {
                let result = self
                    .shell
                    .palette_sources
                    .register(source, data, Some(conn));
                if result.is_ok() {
                    self.listeners.insert(conn, events.clone());
                }
                return respond(result.map(|()| Value::Null));
            }
            Ok(ipc::Request::RemovePalette { source }) => {
                return respond(
                    self.shell
                        .palette_sources
                        .remove(&source, Some(conn))
                        .map(|()| Value::Null),
                );
            }
            _ => {}
        }
        let request = match ipc::live_request(line) {
            None => {
                let (response, effects) = ipc::handle_line(&mut self.shell, line);
                self.perform(effects);
                let _ = reply.send(response);
                return;
            }
            Some(Err(e)) => return respond(Err(e)),
            Some(Ok(request)) => request,
        };
        match request {
            LiveRequest::Tree { window, redact } => {
                self.requests += 1;
                self.trees
                    .insert(self.requests, (reply, TreeQuery::Tree { window, redact }));
                self.commands.push(Command::Describe(self.requests));
            }
            LiveRequest::Find { role, name, window } => {
                self.requests += 1;
                self.trees.insert(
                    self.requests,
                    (reply, TreeQuery::Find { role, name, window }),
                );
                self.commands.push(Command::Describe(self.requests));
            }
            LiveRequest::Act {
                element,
                action,
                value,
            } => {
                if let Err(e) = self.skydive_allows_input(conn) {
                    return respond(Err(e));
                }
                self.commands.push(Command::Act {
                    element,
                    action: computer::element_action(action),
                    value,
                });
                respond(Ok(json!({"queued": true})));
            }
            LiveRequest::Screenshot {
                inline,
                fit,
                exclude_overlay,
            } => {
                self.skydive_shot(skydive::Shot { reply, inline, fit }, exclude_overlay);
            }
            LiveRequest::Input { events } => {
                if let Err(e) = self.skydive_allows_input(conn) {
                    return respond(Err(e));
                }
                match computer::inputs(&events) {
                    Ok(inputs) => {
                        let n = inputs.len();
                        self.commands.extend(inputs.into_iter().map(Command::Input));
                        respond(Ok(json!({"queued": n})));
                    }
                    Err(e) => respond(Err(e)),
                }
            }
            other @ (LiveRequest::SkydiveStart { .. }
            | LiveRequest::SkydiveSubscribe
            | LiveRequest::SkydiveStatus { .. }
            | LiveRequest::SkydiveReview { .. }
            | LiveRequest::SkydiveStop
            | LiveRequest::OverlaySet { .. }
            | LiveRequest::OverlayClear) => {
                respond(self.handle_skydive_live(conn, events, other));
            }
            LiveRequest::Choose { title, options } => {
                if options.is_empty() {
                    return respond(Err("nothing to choose from".to_owned()));
                }
                self.shell.pointer_up();
                self.choices.push(Choice {
                    title: title.unwrap_or_else(|| "Share your screen".to_owned()),
                    options,
                    reply,
                });
            }
            LiveRequest::Press { press } => {
                let actions = self.shell.press(press);
                self.dispatch(actions);
                respond(Ok(Value::Null));
            }
            LiveRequest::RegisterTree { window, nodes } => {
                let Some(id) =
                    WindowId::new(window).filter(|w| self.shell.window_label(*w).is_some())
                else {
                    return respond(Err(format!("unknown window: {window}")));
                };
                if let Some((owner, _)) = self.registered.get(&id)
                    && *owner != conn
                {
                    return respond(Err(format!(
                        "another connection registered window {window}'s tree"
                    )));
                }
                match computer::subtree(id, &nodes) {
                    Ok(subtree) => {
                        self.registered.insert(id, (conn, subtree));
                        self.listeners.insert(conn, events.clone());
                        respond(Ok(json!({"nodes": nodes.len()})));
                    }
                    Err(e) => respond(Err(e)),
                }
            }
        }
    }
}
