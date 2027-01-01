//! The way to other people's servers.

use crate::{Address, Fault};

/// What a server had.
#[derive(Clone, Debug)]
pub struct Answer {
    from: Address,
    bytes: Vec<u8>,
}

/// Gets what is at an address: [`crate::Wire`], or a test's stand-in.
pub trait Web: Send + Sync {
    /// What is at `address`, which may have `most` bytes.
    ///
    /// # Errors
    /// When it cannot be reached, refuses, or has more than that.
    fn get(&self, address: &Address, most: u64) -> Result<Answer, Fault>;
}

impl Answer {
    /// The `bytes` that were at `from` in the end.
    #[must_use]
    pub const fn new(from: Address, bytes: Vec<u8>) -> Self {
        Self { from, bytes }
    }

    /// Where it was, once every redirection was followed.
    #[must_use]
    pub const fn from(&self) -> &Address {
        &self.from
    }

    /// What it was.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The same as text.
    #[must_use]
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.bytes).into_owned()
    }
}
