//! The compositor under a screen that a GPUI client draws and owns: a shell
//! with no windows and no chrome, straight on the seat with nothing to nest
//! in (the login screen, the lock-less installer and first-boot setup).
//!
//! The client is a runtime overlay (see [`mcsapi_compositor::Role`]) that
//! ends the session when it exits. Anything else that connects is given an ID
//! and never placed, so it is never drawn and never focused.

use mcsapi::{WindowId, widgets::Theme};
use mcsapi_compositor::{self as compositor, Compositor, Placement, Role, RuntimeClient};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

/// A shell that shows nothing of its own.
#[derive(Debug, Default)]
struct Bare {
    next_window: u64,
}

impl compositor::Shell for Bare {
    fn map_window(&mut self, _app_id: &str, _title: &str) -> WindowId {
        self.next_window += 1;
        WindowId::new(self.next_window).expect("window IDs start at 1")
    }

    fn unmap_window(&mut self, _window: WindowId) {}

    fn set_output(&mut self, _size: (i32, i32)) {}

    fn focused(&self) -> Option<WindowId> {
        None
    }

    fn placements(&self) -> Vec<Placement> {
        Vec::new()
    }

    fn theme(&self) -> Theme {
        Theme::default()
    }

    /// The overlay asks for its own frames; nothing here changes on its own.
    fn needs_frame(&mut self) -> bool {
        false
    }
}

/// Runs `argv` as the only thing on the screen, an overlay over the whole
/// output, until it exits.
pub fn run(title: &str, argv: Vec<String>) -> Result {
    let client = RuntimeClient::new(argv, Role::Overlay).ends_session(true);
    Compositor::new(Bare::default())
        .title(title)
        .runtime(client)
        .run()?;
    Ok(())
}

/// `derisk-gpui`, when it is installed beside this executable.
pub fn gpui_beside() -> Option<std::path::PathBuf> {
    let path = std::env::current_exe().ok()?.with_file_name("derisk-gpui");
    path.is_file().then_some(path)
}
