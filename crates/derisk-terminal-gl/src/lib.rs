//! OpenGL for derisk's terminal: OpenGL ES 3, or desktop OpenGL 3.3 where
//! only that is offered, over EGL.
//!
//! [`Renderer`] opens the window and draws a [`Picture`] in it: plain slices
//! with the rectangles, the atlas of glyphs and their sizes. It knows nothing
//! of terminals. Every unsafe call to OpenGL and EGL is in this crate, and
//! what those calls rely on is checked here: slice lengths, that the context
//! is current, and that the window and the display outlive it.

#![deny(missing_docs, unsafe_op_in_unsafe_fn)]

mod error;
mod picture;
mod renderer;
mod shaders;
mod target;

pub use error::{DrawError, Error, Failure};
pub use picture::{Atlas, Instance, Picture};
pub use renderer::Renderer;
