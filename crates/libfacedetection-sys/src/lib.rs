//! libfacedetection, a CNN that finds faces in a picture.
//!
//! The C++ is built from the vendored source and called through bindgen's
//! bindings, which stay in this crate: [`Search::run`] is the only way in.
//! It takes a [`Bgr`], whose size and length were checked when it was made.

mod image;
mod search;

/// The library's one function and its buffer sizes, as bindgen writes them.
mod bindings {
    #![allow(non_upper_case_globals, non_camel_case_types, non_snake_case)]

    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

pub use image::{Bgr, ImageError};
pub use search::{Record, Search};
