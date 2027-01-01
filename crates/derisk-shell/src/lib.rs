//! The derisk desktop's state and its rules, with nothing drawn: every part
//! here can be driven headless.
//!
//! - [`shell`]: tiling plus floating, snapped and minimized windows.
//! - [`bar`], [`overview`], [`widgets`]: the top bar, and the overview grid
//!   with its widgets.
//! - [`palette`] and [`prompt`]: the command palette, whose rows come from
//!   [`plugins`].
//! - [`notification_stack`]: the notifications apps sent, and which of them
//!   are on screen.
//! - [`adaptive`]: tablet and desktop profiles and learned app suggestions.
//! - [`effects`]: translucent, blurred panels and low power mode.
//! - [`privacy_display`]: covering the screen while someone else looks at it.
//! - [`indicators`]: the icons for what is so now, such as updates that
//!   download.
//! - [`window_motion`]: where windows are while they move.

#![deny(missing_docs)]

pub mod adaptive;
pub mod bar;
pub mod effects;
pub mod indicators;
pub mod notification_stack;
pub mod overview;
pub mod palette;
pub mod plugins;
pub mod privacy_display;
pub mod prompt;
pub mod shell;
pub mod widgets;
pub mod window_motion;
