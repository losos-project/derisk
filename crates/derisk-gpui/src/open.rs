//! Opening an app by its ID.

use derisk_gpui_kit::launch;
use gpui::{App, Task, WindowHandle, WindowOptions};

use crate::{Program, Root};

/// Runs the app `id` (one of the [`Program`]s) until its window closes.
///
/// # Errors
///
/// Returns an error for an unknown ID without opening anything.
pub fn run(id: &str) -> Result<(), String> {
    run_with(id, None)
}

/// [`run`] on a file, for the apps that open one (the Text Editor), or on a
/// page's action name for the apps that take one (Settings).
///
/// # Errors
///
/// Returns an error for an unknown ID without opening anything.
pub fn run_with(id: &str, path: Option<std::path::PathBuf>) -> Result<(), String> {
    let Some(program) = Program::from_id(id) else {
        return Err(format!("no GPUI app {id}; known: {}", Program::list()));
    };
    launch(
        program.id(),
        program.title(),
        program.size(),
        move |options, cx| program.open(options, path, cx),
    );
    Ok(())
}

impl Program {
    /// Opens this program's window with `options`, on `path` for the
    /// programs that take one.
    fn open(
        self,
        options: WindowOptions,
        path: Option<std::path::PathBuf>,
        cx: &mut App,
    ) -> Task<gpui::Result<WindowHandle<Root>>> {
        cx.open_window(options, move |window, cx| self.root(path, window, cx))
    }
}
