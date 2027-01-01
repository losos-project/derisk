//! What a person reads in a window, for tests: [`Screen`] paints the view
//! without a screen and reads the text back, and no word may be there twice
//! ([`Words`]). [`Sealed`] gives the test a program and an empty home of its
//! own, so it finds the same on every machine.

mod ink;
mod letters;
mod screen;
mod sealed;
mod words;

pub use screen::Screen;
pub use sealed::Sealed;
pub use words::Words;
