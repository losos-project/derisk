//! `derisk setup`: the first-boot setup, before the login screen.
//!
//! Run as root on the seat by the system (LosOS orders it before the display
//! manager). When the machine already has a regular user it exits at once,
//! so it can be started on every boot; otherwise it asks for a language, a
//! keyboard layout, a time zone, a network and the first account (see
//! [`derisk_setup`]), saves them through localectl, timedatectl and homectl,
//! and exits. The display manager then logs that account straight in with
//! the password it was just given ([`derisk_setup::first_login`]); every later
//! login goes through the login screen.

use tracing::info;

use crate::greeter::bare;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

/// What `derisk setup` was asked to do.
#[derive(Debug)]
pub struct Options {
    /// Show the pages even when a regular user exists (for trying them).
    pub force: bool,
    /// Draw the pages but run nothing: no localectl, no account.
    pub dry_run: bool,
    /// The window's size when nested.
    pub size: (i32, i32),
}

impl Default for Options {
    fn default() -> Self {
        Self {
            force: false,
            dry_run: false,
            size: (1280, 800),
        }
    }
}

/// Runs the setup, or returns at once when there is nothing to set up.
///
/// # Errors
/// When the pages cannot be shown: no `derisk-gpui` beside derisk, or no display.
pub fn run(options: &Options) -> Result {
    if !options.force && derisk_setup::apply::configured() {
        info!("a regular user exists; nothing to set up");
        return Ok(());
    }
    let flags = if options.dry_run {
        vec!["--dry-run".to_owned()]
    } else {
        Vec::new()
    };
    let socket = bare::keymap_socket();
    bare::flow("setup", &flags, &[], Some(options.size), Some(&socket))
}
