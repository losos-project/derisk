//! The Image Viewer's state, independent of any UI: the pictures of a folder
//! ([`Gallery`]) and how close the one shown is ([`Zoom`], [`Axis`]).
//!
//! ```
//! use derisk_viewer::{Kind, Zoom};
//!
//! assert_eq!(Kind::of("Screenshot.PNG".as_ref()), Some(Kind::Png));
//! assert_eq!(Zoom::Fit.scale([200.0, 100.0], [100.0, 100.0]), 0.5);
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod axis;
mod gallery;
mod kind;
mod zoom;

pub use axis::Axis;
pub use gallery::{Gallery, Step};
pub use kind::Kind;
pub use zoom::Zoom;

/// App ID of the Image Viewer.
pub const APP_ID: &str = "org.derisk.viewer";
