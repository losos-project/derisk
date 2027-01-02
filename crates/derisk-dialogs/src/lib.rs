//! What derisk's dialogs are asked on behalf of other programs, and what the
//! person answered. `README.md` says how a question reaches its dialog.

#![no_std]
#![deny(missing_docs)]

extern crate alloc;

mod answer;
mod field;
mod line;
mod offer;
mod pages;
mod picture;
mod printing;
mod printout;
mod question;

pub use answer::Answer;
pub use derisk_file_choice::Choice;
pub use field::Field;
pub use line::Line;
pub use offer::{App, Offer};
pub use pages::Pages;
pub use picture::Picture;
pub use printing::Printing;
pub use printout::Printout;
pub use question::Question;
