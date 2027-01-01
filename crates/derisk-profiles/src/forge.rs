//! What GitHub says of an account, which it gives to programs as JSON.

use serde::Deserialize;

use crate::{Account, Address, Fault, Web};

/// An account on GitHub.
#[derive(Debug, Default, Deserialize)]
pub(crate) struct GitHub {
    bio: Option<String>,
    avatar_url: Option<String>,
    blog: Option<String>,
    #[serde(skip)]
    accounts: Vec<Address>,
}

#[derive(Deserialize)]
struct Social {
    url: String,
}

impl GitHub {
    /// Asks GitHub about `account`.
    pub(crate) fn ask(web: &dyn Web, account: &Account) -> Result<Self, Fault> {
        let address = format!("https://api.github.com/users/{}", account.name());
        let unread = || Fault::Unread("api.github.com".into());
        let ask = |address: &str| {
            let address = Address::new(address).ok_or_else(unread)?;
            Ok(web.get(&address, 1 << 20)?.bytes().to_vec())
        };
        let answer = ask(&address)?;
        let mut user: Self = serde_json::from_slice(&answer).map_err(|_| unread())?;
        // Its website is known by now, so this one may fail.
        let accounts = ask(&format!("{address}/social_accounts")).unwrap_or_default();
        let accounts: Vec<Social> = serde_json::from_slice(&accounts).unwrap_or_default();
        let accounts = accounts.iter().filter_map(|it| Address::new(&it.url));
        user.accounts = accounts.collect();
        Ok(user)
    }

    /// What the person wrote about themselves.
    pub(crate) fn about(&self) -> String {
        self.bio.clone().unwrap_or_default().trim().to_owned()
    }

    pub(crate) fn picture(&self) -> Option<Address> {
        Address::new(self.avatar_url.as_deref()?)
    }

    /// The website and the accounts that the person gave as theirs. People
    /// write their website without a scheme too.
    pub(crate) fn own(&self) -> Vec<Address> {
        let site = self.blog.as_deref().unwrap_or_default().trim();
        let site = Address::new(site).or_else(|| Address::new(&format!("https://{site}")));
        self.accounts.iter().cloned().chain(site).collect()
    }
}
