//! What the derisk shell paints itself, on mcsapi's canvas, from the state
//! `derisk-shell` holds.
//!
//! - [`ui`]: the shell's own painting, and [`motion`]: how it moves.
//! - [`wallpaper`]: the desktop background, from a color to a looping video.
//! - [`icons`] and [`theme`]: app icons, and the theme apps are told of.
//! - [`familiarity`]: animations that quicken as the person gets used to the
//!   desktop.
//! - [`tutorial`]: the tour of the desktop the first login starts with.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod familiarity;
pub mod icons;
pub mod motion;
pub mod theme;
pub mod tutorial;
pub mod ui;
pub mod wallpaper;
