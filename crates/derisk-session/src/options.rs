//! How `derisk session` was started, and what the settings say at login.

use std::path::PathBuf;

use mcsapi_compositor::{self as compositor, Role, RuntimeClient};

/// `derisk session` options.
#[derive(Debug, Default)]
pub struct Options {
    /// Run systemd effects (apps as transient units, logind session operations).
    pub execute: bool,
    /// Agent socket path (default `$XDG_RUNTIME_DIR/derisk/agent.sock`).
    pub socket: Option<PathBuf>,
    /// Apps to launch once the session is up.
    pub launch: Vec<String>,
    /// Initial window size.
    pub size: (i32, i32),
    /// Shorten the startup animation.
    pub reduced_motion: bool,
    /// Programs the compositor starts as panels, overlays or apps
    /// ([`RuntimeClient`]), such as GPUI ones.
    pub runtime: Vec<RuntimeClient>,
}

/// Parses a `--runtime` role: `app`, `overlay`, or
/// `panel:<top|bottom|left|right>:<size>[:keyboard]`.
///
/// # Errors
/// Says which part of `text` is not a role, an edge, a size or the flag.
pub fn parse_role(text: &str) -> std::result::Result<Role, String> {
    let mut parts = text.split(':');
    let role = match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some("app"), None, ..) => Role::App,
        (Some("overlay"), None, ..) => Role::Overlay,
        (Some("panel"), Some(edge), Some(size), keyboard) => Role::Panel {
            edge: match edge {
                "top" => compositor::Edge::Top,
                "bottom" => compositor::Edge::Bottom,
                "left" => compositor::Edge::Left,
                "right" => compositor::Edge::Right,
                _ => return Err(format!("unknown panel edge {edge:?}")),
            },
            size: size
                .parse()
                .ok()
                .filter(|size| *size > 0)
                .ok_or_else(|| format!("bad panel size {size:?}"))?,
            keyboard: match keyboard {
                None => false,
                Some("keyboard") => true,
                Some(other) => return Err(format!("unknown panel flag {other:?}")),
            },
        },
        _ => {
            return Err(format!(
                "unknown role {text:?} (app, overlay, or panel:<edge>:<size>[:keyboard])"
            ));
        }
    };
    if parts.next().is_some() {
        return Err(format!("unknown role {text:?}"));
    }
    Ok(role)
}

/// Whether to open Settings on its Default apps page at login: the OS's
/// policy has turned a choice screen on and nothing is chosen on it yet.
/// It comes back every login until there is a choice, as a choice screen
/// should; it is a window like any other, and closing it skips it for now.
pub(super) fn choice_needed() -> bool {
    let settings = derisk_settings_model::default_path()
        .and_then(|path| derisk_settings_model::Settings::load(&path).ok())
        .map(|(settings, _)| settings)
        .unwrap_or_default();
    derisk_settings_model::choice::Policy::load().unanswered(&settings.defaults)
}

/// Whether Settings asks for the desktop to be drawn by the graphics card.
pub(super) fn gpu_rendering() -> bool {
    derisk_settings_model::default_path()
        .and_then(|path| derisk_settings_model::Settings::load(&path).ok())
        .is_some_and(|(settings, _)| settings.power.gpu_rendering)
}
