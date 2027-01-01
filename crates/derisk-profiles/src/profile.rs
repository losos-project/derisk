//! A developer, as the Store shows them.

mod posts;

use crate::{Account, Address, Fault, Post};
pub(crate) use posts::Posts;

/// A developer's accounts and what they posted there.
#[derive(Clone, Debug, Default)]
pub struct Profile {
    about: String,
    picture: Option<Address>,
    accounts: Vec<Account>,
    posts: Vec<Post>,
    silent: Vec<(Account, Fault)>,
}

impl Profile {
    /// What they say of themselves.
    #[must_use]
    pub fn about(&self) -> &str {
        &self.about
    }

    /// Their picture.
    #[must_use]
    pub const fn picture(&self) -> Option<&Address> {
        self.picture.as_ref()
    }

    /// Their accounts and websites, the one the search started from first.
    #[must_use]
    pub fn accounts(&self) -> &[Account] {
        &self.accounts
    }

    /// What they posted in all of them, newest first.
    #[must_use]
    pub fn posts(&self) -> &[Post] {
        &self.posts
    }

    /// The accounts whose posts could not be read, and why.
    #[must_use]
    pub fn silent(&self) -> &[(Account, Fault)] {
        &self.silent
    }
}
