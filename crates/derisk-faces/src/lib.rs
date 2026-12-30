//! Faces in a picture, for derisk's privacy display.
//!
//! [`Detector`] gives the faces libfacedetection's CNN finds as [`Face`]s;
//! the C++ and every call to it are in `libfacedetection-sys`. [`Bgr`], from
//! there, is a checked view of the 8-bit BGR image it reads, and
//! [`yuyv_to_bgr`] and [`grey_to_bgr`] make one from what a webcam sends.
//!
//! The `derisk-faces` binary is the camera side: it reads small frames over
//! V4L2 and prints how many faces each one has. Frames stay in its memory;
//! nothing is written anywhere.

mod detector;
mod image;

pub use detector::{Detector, Face, Rect};
pub use image::{grey_to_bgr, yuyv_to_bgr};
pub use libfacedetection_sys::{Bgr, ImageError};
