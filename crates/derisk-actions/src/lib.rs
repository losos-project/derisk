//! What the derisk desktop can be asked to do, and how the system is made to
//! do it. Nothing here knows the windows: the shell above carries out what
//! concerns them and hands back the rest.
//!
//! - [`action`]: everything the shell can do, as one enum, and its effects.
//! - [`systemd`]: apps as transient units, `sd_notify`, socket activation,
//!   journald, logind session actions and focus-aware resource weights.
//! - [`keys`]: keyboard shortcuts, [`menu`] and [`tray`]: the global menu and
//!   the tray, and [`assistant`]: requests in words, each made into actions.
//! - [`conversation`]: requests and their progress, shown in the palette.
//! - [`idle`]: dimming, locking and suspending when nobody uses the session.
//! - [`privacy`]: forgetting recent files and emptying old trash.
//! - [`report`]: offering to report what failed.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod action;
pub mod assistant;
pub mod conversation;
pub mod idle;
pub mod keys;
pub mod menu;
pub mod privacy;
pub mod report;
pub mod systemd;
pub mod tray;
