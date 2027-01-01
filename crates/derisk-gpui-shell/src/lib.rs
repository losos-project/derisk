//! What the session draws over the desktop, offscreen inside its compositor
//! (`smithay-gpui`).
//!
//! [`bar`] is the top bar, which also runs as a client of its own:
//! `--runtime panel:top:32 "derisk-gpui bar"`. The rest are [`overlay`]s, a
//! window each: the [`palette`], the dialogs' [`sheet`], the notifications'
//! [`cards`], the [`widgets`] and the [`sketch`] of the overview, the
//! on-screen keyboard ([`osk`]), the tour's [`guide`], the [`caption`] and the
//! privacy display's [`cover`], what a key just did ([`osd`]), and a narrow
//! screen's [`dock`].

#![deny(missing_docs)]

pub mod bar;
pub mod caption;
pub mod cards;
pub mod cover;
pub mod dock;
pub mod guide;
pub mod icon;
pub mod osd;
pub mod osk;
pub mod overlay;
pub mod palette;
pub mod sheet;
pub mod sketch;
pub mod widgets;
