//! Calendars in the iCalendar format (RFC 5545): the `.ics` files and links
//! that calendar services and apps share.
//!
//! [`Calendar`] reads one and says what is on between two days, in the time
//! zone the person is in. [`Shelf`] keeps the calendars a person added, with
//! a copy of each, so that they show without a network.

#![deny(missing_docs)]

mod calendar;
mod component;
mod event;
mod length;
mod line;
mod moment;
mod repeat;
mod shelf;
mod source;
mod written;
mod zone;

pub use calendar::{Calendar, Occurrence};
pub use chrono::{Datelike, Days, Months, NaiveDate, NaiveDateTime, NaiveTime};
pub use shelf::{Entry, Shelf};
pub use source::{Problem, Source};
pub use zone::Zone;
