//! The pages `derisk installer` and `derisk setup` are drawn with: a card
//! over the desktop's wallpaper with the page's dots, title and subtitle
//! above, its body in the middle and Back and the forward button under it.
//!
//! The kit is views' building blocks, as the egui `wizard` module was: a
//! [`Card`] for the frame, [`Rows`] for a list to pick from, [`Field`] for
//! a labelled text field, and the small [`parts`] (a notice, a spinner with
//! a line, the steps of work in progress).

mod card;
mod field;
mod forward;
mod network;
mod parts;
mod qr;
mod report;
mod rows;
mod stack;

pub use card::Card;
pub use field::Field;
pub use forward::Forward;
pub use network::NetworkView;
pub use parts::{busy, notice, scrolling, steps};
pub use qr::qr;
pub use report::ReportPage;
pub use rows::{Row, Rows};
pub use stack::Stack;
