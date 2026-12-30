//! Why there is no renderer, or no frame.

use std::rc::Rc;

use winit::window::Window;

/// Why the window cannot be drawn with OpenGL.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// EGL has no display, or the window could not be opened.
    #[error("no OpenGL display: {0}")]
    Display(String),
    /// Neither version of OpenGL is offered.
    #[error("no OpenGL ES 3 or OpenGL 3.3 context: {0}")]
    Context(#[source] Box<glutin::error::Error>),
    /// The window cannot be drawn into.
    #[error("no OpenGL surface for the window: {0}")]
    Surface(String),
    /// OpenGL works, but on the CPU, which the caller did not ask for.
    #[error("OpenGL is drawn in software here ({0}), which the software renderer does faster")]
    Software(String),
    /// The program, or another object it needs, was not made.
    #[error("the shaders did not build: {0}")]
    Shader(String),
}

/// A window that could not be given a renderer, if one was made, and why
/// not.
pub type Failure = (Option<Rc<Window>>, Error);

/// Why a picture was not drawn.
#[derive(Debug, thiserror::Error)]
pub enum DrawError {
    /// The atlas's pixels are not one byte for each of its pixels.
    #[error("{len} bytes are not a {width}×{height} atlas")]
    Atlas {
        /// The pixels' length.
        len: usize,
        /// The width given.
        width: u32,
        /// The height given.
        height: u32,
    },
    /// The changed rows are not rows of the atlas.
    #[error("rows {start} to {end} are not in the atlas")]
    Rows {
        /// The first changed row.
        start: u32,
        /// The row after the last.
        end: u32,
    },
    /// The GPU has no memory for the rectangles.
    #[error("no memory on the GPU for {0} rectangles")]
    Memory(usize),
    /// Another context is current, and this one could not be made so.
    #[error("making the OpenGL context current: {0}")]
    Current(#[source] glutin::error::Error),
    /// The picture was drawn but not shown.
    #[error("swapping buffers: {0}")]
    Swap(#[source] glutin::error::Error),
}
