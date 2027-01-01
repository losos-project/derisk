//! derisk's xdg-desktop-portal backend, `xdg-desktop-portal-derisk`.
//!
//! xdg-desktop-portal is the frontend every Flatpak app talks to; it hands
//! each request to the backend the desktop's `derisk-portals.conf` names.
//! This backend serves what only derisk knows:
//!
//! | Interface | From |
//! | --- | --- |
//! | `Settings` (`org.freedesktop.appearance`) | the theme derisk publishes, so GTK 4, Qt, Firefox and Electron apps follow dark mode and the accent |
//! | `FileChooser` | Files, run as `derisk-gpui choose` ([`chooser`]) |
//! | `Screenshot` | the compositor, over the agent socket; an area or a color picked with `derisk-gpui pick` ([`pick`]) |
//! | `Wallpaper` | derisk's settings file, which the session watches: the desktop's picture, the lock screen's, or both |
//! | `Background` | which apps have windows, over the agent socket |
//! | `Inhibit` | the session for the screen staying on, logind for not sleeping ([`inhibit`]) |
//! | `Access`, `Account`, `DynamicLauncher` | the person, whom `derisk-gpui ask` asks ([`dialogs`]) |
//! | `AppChooser` | the person, from the apps that `derisk-gpui open-with` shows |
//! | `Print` | the person, whom `derisk-gpui print` asks for a printer; the document goes to CUPS's `lp` |
//!
//! Beside the portals it serves gcr's `org.gnome.keyring.SystemPrompter`, in
//! place of gcr's GTK program: gnome-keyring and GPG ask for passwords there
//! ([`prompter`]).
//!
//! A question is always this backend's own window, never the asking app's,
//! and without `derisk-gpui` the answer is no. What has no window, such as
//! notifications, is left to the GTK backend, which `derisk-portals.conf`
//! lists after this one.

#![deny(missing_docs)]

pub mod agent;
pub mod appearance;
pub mod apps;
pub mod chooser;
pub mod dialogs;
pub mod files;
mod frontend;
pub mod inhibit;
mod options;
pub mod pick;
pub mod portal;
mod print;
pub mod prompter;
mod request;

/// The bus name xdg-desktop-portal looks for, from `derisk.portal`.
pub const BUS_NAME: &str = "org.freedesktop.impl.portal.desktop.derisk";
