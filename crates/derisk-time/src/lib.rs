//! A dependency-free civil clock for the top bar, the lock screen, the login
//! screen and widgets, and the time zone files it reads.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod clock;
mod cursor;
mod header;
mod posix;
mod zone;

pub use clock::Clock;
pub use zone::utc_offset;
