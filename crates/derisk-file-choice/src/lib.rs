//! What an app asks of the file picker, and what it is told was picked.
//!
//! The picker is Files, run as `derisk-gpui choose`. derisk's portal, a
//! service with no windows, starts it, writes a [`Request`] to its standard
//! input, and reads an [`Answer`] from its standard output, each a line of
//! JSON.
//! Without an answer the person cancelled. Files and folders are `file://`
//! addresses, as in the portal, since a path need not be text.
//!
//! ```
//! use derisk_file_choice::{Filter, Request, Rule, What};
//!
//! let request = Request {
//!     title: "Open a picture".into(),
//!     what: What::Files,
//!     filters: vec![Filter::new("Pictures", [Rule::Type("image/*".into())])],
//!     ..Request::default()
//! };
//! assert_eq!(Request::read(&request.line()?)?, request);
//! # Ok::<(), serde_json::Error>(())
//! ```

#![deny(missing_docs)]

mod answer;
mod request;

pub use answer::Answer;
pub use request::{Choice, Filter, Request, Rule, What};
