//! Answering `derisk-agent mcp` and a second `derisk-agent`, which reach
//! the open window through its control socket.

use derisk_agent_preview::{Preview, PreviewSource, PreviewStatus};
use derisk_words::t;
use gpui::Context;
use serde_json::{Value, json};

use super::{Agent, RightTab};

impl Agent {
    /// Answers the requests that arrived; whether there were any.
    pub(super) fn answer_control(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(control) = &self.control else {
            return false;
        };
        let requests: Vec<_> = control.try_iter().collect();
        let any = !requests.is_empty();
        for request in requests {
            let reply = self.handle_control(&request.request, cx);
            request.reply.send(reply).ok();
        }
        any
    }

    fn handle_control(&mut self, request: &Value, cx: &mut Context<Self>) -> Value {
        match request["method"].as_str() {
            Some("preview_run") => {
                match serde_json::from_value::<PreviewSource>(request["source"].clone()) {
                    Ok(source) => {
                        self.run_preview(&source);
                        self.right_tab = RightTab::Preview;
                        match &self.preview_error {
                            Some(error) => json!({"ok": false, "error": error}),
                            None => json!({"ok": true}),
                        }
                    }
                    Err(error) => json!({"ok": false, "error": error.to_string()}),
                }
            }
            Some("preview_status") => self.preview_report(),
            Some("store_changed") => {
                self.reload();
                json!({"ok": true})
            }
            Some("ask") => {
                self.ask(request["text"].as_str().unwrap_or_default(), cx);
                cx.activate(true);
                json!({"ok": true})
            }
            _ => json!({"ok": false, "error": "unknown method"}),
        }
    }

    fn preview_report(&mut self) -> Value {
        let Some(preview) = &mut self.preview else {
            return json!({"ok": true, "status": "nothing is running",
                "last_error": self.preview_error});
        };
        let status = match preview.status() {
            PreviewStatus::Running => "running".to_owned(),
            PreviewStatus::Exited { message } => t!("exited: %{message}", message),
        };
        json!({"ok": true, "source": preview.source().label(), "status": status,
            "seconds_running": preview.uptime().as_secs(), "stderr": preview.stderr()})
    }

    /// Starts `source` in place of the app that was running.
    pub(super) fn run_preview(&mut self, source: &PreviewSource) {
        self.preview = None;
        match Preview::spawn(source.clone(), self.waker()) {
            Ok(preview) => {
                self.preview = Some(preview);
                self.preview_error = None;
            }
            Err(error) => {
                self.preview_error = Some(t!(
                    "could not start %{source}: %{error}",
                    source = source.label(),
                    error
                ));
            }
        }
    }
}
