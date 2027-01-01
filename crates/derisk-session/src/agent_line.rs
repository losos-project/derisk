//! Requests on the agent protocol.

use derisk_words::t;
use std::sync::mpsc;

use derisk_ipc::ipc::{self, InputEvent, LiveRequest};
use mcsapi_compositor::Command;
use serde_json::{Value, json};

use super::{access::TreeQuery, dialogs::Choice, enhanced_assistance, session::Session};
use derisk_services::computer;

/// What a request comes to: a result, or why it was refused.
pub(super) type Answer = Result<Value, String>;

/// Sends `answer` as the response to a request.
pub(super) fn respond(reply: &mpsc::Sender<String>, answer: Answer) {
    let line = match answer {
        Ok(result) => json!({"ok": true, "result": result}),
        Err(error) => json!({"ok": false, "error": error}),
    };
    let _ = reply.send(line.to_string());
}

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
        if let Some(answer) = self.register_owned(conn, line, events) {
            return respond(&reply, answer);
        }
        match ipc::live_request(line) {
            None => {
                let (response, effects) = ipc::handle_line(&mut self.shell, line);
                self.perform(effects);
                let _ = reply.send(response);
            }
            Some(Err(e)) => respond(&reply, Err(e)),
            Some(Ok(request)) => self.live_request(conn, request, reply, events),
        }
    }

    /// Handles a request only a live session answers.
    fn live_request(
        &mut self,
        conn: u64,
        request: LiveRequest,
        reply: mpsc::Sender<String>,
        events: &mpsc::Sender<String>,
    ) {
        let answer = match request {
            LiveRequest::Tree { window, redact } => {
                return self.describe(reply, TreeQuery::Tree { window, redact });
            }
            LiveRequest::Find { role, name, window } => {
                return self.describe(reply, TreeQuery::Find { role, name, window });
            }
            LiveRequest::Screenshot {
                inline,
                fit,
                exclude_overlay,
            } => {
                let shot = enhanced_assistance::Shot { reply, inline, fit };
                return self.enhanced_assistance_shot(shot, exclude_overlay);
            }
            LiveRequest::Question { question } => self.ask_person(conn, question, events),
            LiveRequest::Choose { title, options } => {
                if !options.is_empty() {
                    self.shell.pointer_up();
                    self.choices.push(Choice {
                        title: title.unwrap_or_else(|| t!("Share your screen").to_owned()),
                        options,
                        reply,
                    });
                    return;
                }
                Err("nothing to choose from".to_owned())
            }
            LiveRequest::Act {
                element,
                action,
                value,
            } => self.enhanced_assistance_allows_input(conn).map(|()| {
                self.commands.push(Command::Act {
                    element,
                    action: computer::element_action(action),
                    value,
                });
                json!({"queued": true})
            }),
            LiveRequest::Monitors {
                seen: Some(seen), ..
            } => return self.watch_monitors(seen, reply),
            LiveRequest::Monitors {
                settings, moved, ..
            } => Ok(self.monitors_asked(settings.as_deref(), moved.as_deref())),
            LiveRequest::Input { events } => self.agent_input(conn, &events),
            LiveRequest::Press { press } => {
                let actions = self.shell.press(press);
                self.dispatch(actions);
                Ok(Value::Null)
            }
            LiveRequest::RegisterTree { window, nodes } => {
                self.register_tree(conn, window, &nodes, events)
            }
            enhanced_assistance @ (LiveRequest::EnhancedAssistanceStart { .. }
            | LiveRequest::EnhancedAssistanceSubscribe
            | LiveRequest::EnhancedAssistanceStatus { .. }
            | LiveRequest::EnhancedAssistanceReview { .. }
            | LiveRequest::EnhancedAssistanceStop
            | LiveRequest::OverlaySet { .. }
            | LiveRequest::OverlayClear) => {
                self.handle_enhanced_assistance_live(conn, events, enhanced_assistance)
            }
        };
        respond(&reply, answer);
    }

    /// Asks the compositor for the accessibility tree, to answer `query` from.
    fn describe(&mut self, reply: mpsc::Sender<String>, query: TreeQuery) {
        self.requests += 1;
        self.trees.insert(self.requests, (reply, query));
        self.commands.push(Command::Describe(self.requests));
    }

    fn agent_input(&mut self, conn: u64, events: &[InputEvent]) -> Answer {
        self.enhanced_assistance_allows_input(conn)?;
        let inputs = computer::inputs(events)?;
        let queued = inputs.len();
        self.commands.extend(inputs.into_iter().map(Command::Input));
        Ok(json!({"queued": queued}))
    }
}
