//! What an app in a sandbox may ask of the desktop.
//!
//! Who has the agent socket can read the screen and type. An app gets another
//! one, which takes the requests here alone: a browser can put its tabs in the
//! palette and its menus in the top bar, and learns nothing of other windows.

use serde_json::{Value, json};

use derisk_actions::action::Action;
use derisk_shell::shell::Shell;
use mcsapi::WindowId;

use super::{Request, state::state};

/// An app in a sandbox, by the ID that Flatpak gives it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct App(String);

/// What becomes of an app's request.
#[derive(Clone, Debug, PartialEq)]
pub enum AppRequest {
    /// It is answered already.
    Answered(Value),
    /// It may go on as this line, which reads the same to every parser.
    Passed(String),
}

impl App {
    /// The app called `id`.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// The name its data has in the palette: `danube` for `org.losos.Danube`.
    fn source(&self) -> String {
        let name = self.0.rsplit('.').next().unwrap_or_default();
        name.to_ascii_lowercase()
    }

    fn has(&self, shell: &Shell, window: WindowId) -> bool {
        let label = shell.window_label(window);
        label.is_some_and(|(app, _)| app == self.0)
    }

    /// What `line` comes to.
    ///
    /// # Errors
    /// When it is no request, or not one for an app in a sandbox.
    pub fn request(&self, shell: &Shell, line: &str) -> Result<AppRequest, String> {
        // A key that is there twice is read once, here, so that what is
        // checked is what is done.
        let value: Value = serde_json::from_str(line).map_err(|e| format!("bad request: {e}"))?;
        let line = value.to_string();
        let allowed = match serde_json::from_value(value) {
            Ok(Request::State) => {
                let mut windows = state(shell).windows;
                windows.retain(|window| window.app_id == self.0);
                return Ok(AppRequest::Answered(json!({ "windows": windows })));
            }
            Ok(Request::RegisterMenu { window, .. }) => {
                WindowId::new(window).is_some_and(|window| self.has(shell, window))
            }
            Ok(Request::RegisterPalette { source, .. } | Request::RemovePalette { source }) => {
                source == self.source()
            }
            // Its address bar, for the person who is in its window.
            Ok(Request::Dispatch { actions }) => {
                let palette = Action::Palette {
                    visible: Some(true),
                };
                actions == [palette] && shell.focused().is_some_and(|w| self.has(shell, w))
            }
            _ => false,
        };
        if allowed {
            Ok(AppRequest::Passed(line))
        } else {
            Err("an app in a sandbox cannot ask for this".to_owned())
        }
    }
}
