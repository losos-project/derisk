//! derisk: an adaptive, agent-first Wayland desktop shell built on
//! [mcsapi](https://github.com/dasmatus/mcsapi).
//!
//! mcsapi supplies workspaces, focus and tiling policy in Smithay's logical
//! coordinates. derisk layers the rest of a desktop on top:
//!
//! - [`shell`]: tiling plus floating, snapped and minimized windows, and
//!   Windows-style dragging with edge/corner snapping and Snap Assist.
//! - [`decorations`]: the window buttons the top bar shows for the
//!   focused window.
//! - [`adaptive`]: tablet/desktop profiles and learned app suggestions.
//! - [`keyboard`]: the on-screen keyboard and its word prediction.
//! - [`overview`]: the overview grid and its widgets.
//! - [`desktop`]: installed apps and their actions from `.desktop` files.
//! - [`apps`] and [`icons`]: app names and icon theme icons for app IDs.
//! - [`menu`]: the global menu.
//! - [`palette`] and [`prompt`]: the command palette (Super+Space), the center of the
//!   workflow: apps, windows, commands, settings and files in one search,
//!   with the assistant as the fallback.
//! - [`tray`]: monochrome system tray icons.
//! - [`animation`]: the startup animation.
//! - [`familiarity`]: animations that quicken as the person gets used to
//!   the desktop.
//! - [`effects`]: translucent, blurred panels and low power mode.
//! - [`assistant`] and [`ipc`]: natural-language and agent control, and
//!   [`mcp`]: the agent tools as an MCP server, and [`model`]: requests
//!   the assistant's rules don't follow, carried out by a language model.
//! - [`conversation`]: requests and their progress, shown in the palette.
//! - [`notification_stack`]: the notifications apps send the session over
//!   D-Bus, and which of them are on screen.
//! - [`keys`]: keyboard shortcuts.
//! - [`tutorial`]: the tour of the desktop the first login starts with.
//! - [`lock`] and [`greetd`]: the lock screen, and the login conversation
//!   `derisk greeter` holds with `derisk display-manager` (or greetd);
//!   [`polkit`]: the dialog the session's polkit agent shows.
//! - [`backlight`]: turning the backlight down while a password is typed.
//! - [`idle`]: dimming, locking and suspending when nobody uses the
//!   session, through swayidle.
//! - [`systemd`]: apps as transient units, `sd_notify`, socket activation,
//!   journald, logind session actions and focus-aware resource weights.
//! - [`ui`]: what the shell paints itself.
//! - [`privacy`]: forgetting recent files and emptying old trash.
//! - [`report`]: offering to report a window that stopped responding, a
//!   failed service or an action that never finished as an issue, and the
//!   page that shows the report before it is sent.
//! - [`privacy_display`]: covering the screen while someone else looks at
//!   it, Samsung's privacy display in software.
//! - [`wallpaper`]: the desktop background, from a color to a looping video.
//! - [`setup`], [`install`], [`locale`] and [`network`]: what the installer
//!   (`derisk installer`) and first-boot setup (`derisk setup`) work with: the
//!   backend protocol an installer speaks, languages, keyboard layouts and
//!   time zones, and Wi-Fi. `derisk-gpui` draws their pages.
//!
//! Each layer is a crate of its own, re-exported here at the paths it always
//! had. From the bottom: `derisk-geom`, `derisk-desktop`, `derisk-install` and
//! `derisk-login`; `derisk-actions` (what can be asked for, and systemd);
//! `derisk-keyboard`; `derisk-shell` (the desktop's state, headless);
//! `derisk-shell-ui` (what the shell paints); and `derisk-ipc` (agents, MCP
//! and the language model). The `host` feature adds `derisk-services`,
//! `derisk-polkit`, `derisk-notifications`, `derisk-screensaver`, `derisk-dm`
//! and, above them all, `derisk-session`.
//!
//! ```
//! use derisk::{action::Action, geom::rect, shell::Shell, snap::SnapZone};
//!
//! let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
//! let (editor, _) = shell.map_window("editor", "notes.txt");
//! shell.map_window("terminal", "~");
//! shell.apply(Action::Snap { window: Some(editor.get()), zone: SnapZone::Left })?;
//! assert_eq!(shell.placements().len(), 2);
//! # Ok::<(), derisk::shell::Error>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod setup;

// The shell is made of crates of its own, one for each layer; their modules
// stay at the paths they had when all of it was one crate.
pub use derisk_actions::{
    action, assistant, conversation, idle, keys, menu, privacy, report, systemd, tray,
};
pub use derisk_desktop::{apps, desktop};
pub use derisk_geom::{decorations, geom, snap};
pub use derisk_install::{install, locale, network};
pub use derisk_ipc::{ipc, mcp, model};
pub use derisk_keyboard as keyboard;
pub use derisk_login::{backlight, greetd, lock, polkit};
pub use derisk_motion as animation;
pub use derisk_setup::password_age;
pub use derisk_shell::{
    adaptive, bar, effects, notification_stack, overview, palette, plugins, privacy_display,
    prompt, shell, widgets, window_motion,
};
pub use derisk_shell_ui::{familiarity, icons, motion, theme, tutorial, ui, wallpaper};
pub use derisk_time as time;
pub use mcsapi;
