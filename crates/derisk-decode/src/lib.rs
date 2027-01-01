//! Decodes pictures from strangers in a process that can do nothing else: it
//! gets the file's bytes and answers with plain pixels, which are checked. The
//! worst that a picture made to attack can do is look wrong. The process is
//! this same program, so its `main` has to call [`Decoder::serve`] when it is
//! started with [`Decoder::word`].

#![deny(missing_docs)]

mod cell;
mod decoder;
mod fault;
mod pixels;

pub use decoder::Decoder;
pub use fault::Fault;
