//! Pictures of the screen, saved for the person or sent to an agent.

use derisk_words::t;
use std::{path::PathBuf, sync::mpsc};

use derisk_time::Clock;
use mcsapi_compositor::Capture;
use serde_json::json;
use tracing::info;

use super::session::Session;
use derisk_services::computer;

/// A screenshot the person took, saved: where, and what was blacked out
/// in it when screenshots are redacted.
pub(super) type Saved = (PathBuf, Option<derisk_redact::Report>);

/// A screenshot being saved: it, or why it was not.
pub(super) type Saving = mpsc::Receiver<std::result::Result<Saved, String>>;

/// Blacks out the secrets in `capture` when `hints` is there, which is
/// when screenshots are redacted, and says what went black. Reading the
/// screen's text takes a second or two, so this runs on the thread that
/// encodes the picture.
pub(super) fn redact(
    capture: &mut Capture,
    hints: Option<Vec<derisk_redact::Hint>>,
) -> Option<derisk_redact::Report> {
    let hints = hints?;
    let report = derisk_redact::redact(
        capture.width,
        capture.height,
        &mut capture.rgba,
        &hints,
        derisk_redact::Ocr::shared(),
    );
    info!(
        boxes = report.boxes.len(),
        unread = report.unread.as_deref().unwrap_or(""),
        "redacted a screenshot"
    );
    Some(report)
}

impl Session {
    pub(super) fn captured(&mut self, request: u64, frame: std::result::Result<Capture, String>) {
        // Hints are in logical coordinates, the capture in pixels.
        let scale = match (&frame, self.output.0) {
            (Ok(capture), width) if width > 0 => f64::from(capture.width) / f64::from(width),
            _ => 1.0,
        };
        let hints = self
            .redact_hints
            .remove(&request)
            .map(|hints| computer::scale_hints(hints, scale));
        if let Some(i) = self.pictures.0.iter().position(|r| *r == request) {
            self.pictures.0.swap_remove(i);
            let clock = Clock::now_local();
            let stamp = format!(
                "{}-{:02}-{:02} {:02}-{:02}",
                clock.year, clock.month, clock.day, clock.hour, clock.minute
            );
            let (tx, rx) = mpsc::channel();
            self.pictures.1.push(rx);
            // Encoding takes a while; keep it off the compositor thread.
            std::thread::spawn(move || {
                let saved = frame.and_then(|mut capture| {
                    let report = redact(&mut capture, hints);
                    let png = computer::png(&capture)?;
                    let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
                    let dir = PathBuf::from(home).join("Pictures").join("Screenshots");
                    computer::save_picture(&dir, &stamp, &png)
                        .map(|path| (path, report))
                        .map_err(|e| e.to_string())
                });
                let _ = tx.send(saved);
            });
            return;
        }
        let Some(shot) = self.shots.remove(&request) else {
            return;
        };
        // Encoding takes a while; keep it off the compositor thread.
        std::thread::spawn(move || {
            let result = frame.and_then(|mut capture| {
                let report = redact(&mut capture, hints);
                let png = computer::png(&capture)?;
                let dir = computer::screenshot_dir()
                    .ok_or_else(|| "XDG_RUNTIME_DIR is not set".to_owned())?;
                let path = computer::save_screenshot(&dir, request, &png)
                    .map_err(|e| t!("cannot save the screenshot: %{error}", error = e))?;
                let mut result = json!({
                    "path": path,
                    "width": capture.width,
                    "height": capture.height,
                    "redacted": report.map_or(json!(false), |r| json!({
                        "blacked_out": r.summary(),
                        "unread": r.unread,
                    })),
                });
                if shot.inline {
                    result["png_base64"] = json!(computer::base64(&shot.fitted(&capture, png)?));
                }
                Ok(result)
            });
            let line = match result {
                Ok(result) => json!({"ok": true, "result": result}),
                Err(error) => json!({"ok": false, "error": error}),
            };
            let _ = shot.reply.send(line.to_string());
        });
    }
}
