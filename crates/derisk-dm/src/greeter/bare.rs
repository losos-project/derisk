//! The compositor under a screen that a GPUI client draws and owns: a shell
//! with no windows and no chrome, straight on the seat with nothing to nest
//! in (the login screen, the installer and first-boot setup).
//!
//! The client is a runtime overlay (see [`mcsapi_compositor::Role`]) that
//! ends the session when it exits. Anything else that connects is given an ID
//! and never placed, so it is never drawn and never focused.

use mcsapi::WindowId;
use std::{
    io::{BufRead, BufReader},
    os::unix::{fs::PermissionsExt, net::UnixListener},
    path::{Path, PathBuf},
    thread,
};

use mcsapi_compositor::{
    self as compositor, Command, Compositor, Placement, Remote, Renderer, Role, RuntimeClient,
};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

/// A shell that shows nothing of its own.
#[derive(Debug, Default)]
struct Bare {
    next_window: u64,
    commands: Vec<Command>,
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

    /// The overlay asks for its own frames; nothing here changes on its own.
    fn needs_frame(&mut self) -> bool {
        false
    }

    fn take_commands(&mut self) -> Vec<Command> {
        std::mem::take(&mut self.commands)
    }
}

/// Runs `argv` as the only thing on the screen, an overlay over the whole
/// output, until it exits. `drawn` by what it says, if anything.
fn run(
    title: &str,
    argv: Vec<String>,
    size: Option<(i32, i32)>,
    keymap: Option<&Path>,
    drawn: Option<Renderer>,
) -> Result {
    let client = RuntimeClient::new(argv, Role::Overlay).ends_session(true);
    let mut compositor = Compositor::new(Bare::default())
        .title(title)
        .runtime(client);
    if let Some(renderer) = drawn {
        compositor = compositor.renderer(renderer);
    }
    // Only set when nested in another session, to try a screen's size.
    if let Some((width, height)) = size {
        compositor = compositor.size(width, height);
    }
    let served = keymap
        .map(|path| serve_keymaps(path, compositor.remote()))
        .transpose();
    let ended = compositor.run();
    if let Some(path) = keymap {
        let _ = std::fs::remove_file(path);
    }
    served?;
    ended?;
    Ok(())
}

/// Listens at `path` for the setup's client to say which keyboard layout to
/// type in, a line each (`sk`, or `sk qwerty` for a variant), and switches the
/// seat to it: a client cannot change the compositor's keymap, and the layout
/// picked is tried straight away.
fn serve_keymaps(path: &Path, remote: Remote<Bare>) -> std::io::Result<()> {
    let _ = std::fs::remove_file(path);
    let listener = UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            for line in BufReader::new(stream)
                .lines()
                .map_while(std::result::Result::ok)
            {
                let (layout, variant) = line.split_once(' ').unwrap_or((&line, ""));
                let (layout, variant) = (layout.to_owned(), variant.to_owned());
                remote.run(move |bare| {
                    bare.commands.push(Command::Keymap {
                        layout,
                        variant,
                        options: String::new(),
                    });
                });
            }
        }
    });
    Ok(())
}

/// Where the setup's keymap socket goes: `/run` for root, which `derisk
/// setup` is, and the temporary directory elsewhere.
#[must_use]
pub fn keymap_socket() -> PathBuf {
    let run = Path::new("/run");
    let dir = if std::fs::metadata(run).is_ok_and(|m| !m.permissions().readonly()) {
        run.to_path_buf()
    } else {
        std::env::temp_dir()
    };
    dir.join(format!("derisk-setup-keymap-{}.sock", std::process::id()))
}

/// `derisk-gpui`, when it is installed beside this executable.
#[must_use]
pub fn gpui_beside() -> Option<std::path::PathBuf> {
    let path = std::env::current_exe().ok()?.with_file_name("derisk-gpui");
    path.is_file().then_some(path)
}

/// Draws the flow `subcommand` (`installer`, `setup`, `greeter`) with
/// `derisk-gpui` until it ends. `flags` follow the subcommand, and
/// `command`, when there is one, goes behind `--`.
///
/// # Errors
///
/// When `derisk-gpui` is not installed beside this executable, or the
/// compositor cannot run.
pub fn flow(
    subcommand: &str,
    flags: &[String],
    command: &[String],
    size: Option<(i32, i32)>,
    keymap: Option<&Path>,
) -> Result {
    let gpui = gpui_beside().ok_or_else(|| {
        format!("derisk {subcommand} needs derisk-gpui, which is not installed beside derisk")
    })?;
    let mut argv = vec![gpui.to_string_lossy().into_owned(), subcommand.to_owned()];
    argv.extend(flags.iter().cloned());
    if let Some(path) = keymap {
        argv.extend([
            "--keymap-socket".to_owned(),
            path.to_string_lossy().into_owned(),
        ]);
    }
    if !command.is_empty() {
        argv.push("--".to_owned());
        argv.extend(command.iter().cloned());
    }
    // The display manager starts the login screen again without the graphics
    // card if its driver crashes. Nobody does that for the other two, without
    // which there is no system to log in to.
    let drawn = (subcommand != "greeter").then_some(Renderer::Software);
    run(&format!("derisk {subcommand}"), argv, size, keymap, drawn)
}
