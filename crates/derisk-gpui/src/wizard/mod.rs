//! The pages `derisk installer` and `derisk setup` are drawn with: the
//! website's front page, with a page's words where its story is and the
//! picture beside them moving on from page to page.
//!
//! The kit is views' building blocks: a [`Page`] for the words around a
//! body, a [`Stage`] for the picture (six looks of `derisk-scene`, chosen
//! with `DERISK_LOOK`), [`Rows`] for a list to pick from, [`Field`] for
//! a labelled text field, and the small [`parts`] (a notice, a spinner with
//! a line, the steps of work in progress).

mod field;
mod forward;
mod network;
mod page;
mod parts;
mod press;
mod qr;
mod report;
mod rows;
mod sentence;
mod stack;
mod stage;

pub use field::Field;
pub use forward::Forward;
pub use network::NetworkView;
pub use page::Page;
pub use parts::{Current, alarm, busy, filled, notice, scrolling, steps};
pub use qr::qr;
pub use report::ReportPage;
pub use rows::{Row, Rows};
pub use sentence::Sentence;
pub use stack::Stack;
pub use stage::Stage;
