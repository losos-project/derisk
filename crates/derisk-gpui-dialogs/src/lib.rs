//! The dialogs that ask the person on behalf of other programs, each in a
//! window of this process: a program never draws the question it asks, nor
//! answers it. Enter does not say yes either, for a person who types while
//! one opens agrees to nothing.

#![deny(missing_docs)]

mod ask;
mod dialog;
mod open_with;
mod print;
mod said;
mod told;

pub use ask::Ask;
pub use dialog::Dialog;
pub use open_with::OpenWith;
pub use print::Print;
pub use said::Said;
