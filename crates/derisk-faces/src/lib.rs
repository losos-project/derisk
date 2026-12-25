//! Faces in a picture, for derisk's privacy display.
//!
//! [`Detector`] wraps libfacedetection's CNN (`libfacedetection-sys`, built
//! from the vendored source) in a type that owns the buffers the C++ writes
//! to, so nothing it hands back outlives them, and that holds a lock across
//! each call, because the library fills its weights into globals on first use.
//! [`Bgr`] is a checked view of the 8-bit BGR image it reads, and
//! [`yuyv_to_bgr`] and [`grey_to_bgr`] make one from what a webcam sends.
//!
//! The `derisk-faces` binary is the camera side: it reads small frames over
//! V4L2 and prints how many faces each one has. Frames stay in its memory;
//! nothing is written anywhere.

mod detector;
mod image;

pub use detector::{Detector, Face, Rect};
pub use image::{Bgr, ImageError, grey_to_bgr, yuyv_to_bgr};
