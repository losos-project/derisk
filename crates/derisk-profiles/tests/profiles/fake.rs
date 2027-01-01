//! Servers that answer what a test tells them.

use std::{collections::HashMap, sync::Mutex};

use derisk_profiles::{Address, Answer, Fault, Finder, Lead, Profile, Web};

/// The internet of one test.
#[derive(Default)]
pub struct Net {
    pages: HashMap<String, Result<(String, String), Fault>>,
    asked: Mutex<Vec<String>>,
}

impl Net {
    /// With `body` at `address`.
    pub fn with(self, address: &str, body: &str) -> Self {
        self.sent(address, address, body)
    }

    /// With `body` at `to`, where `address` sends whoever asks.
    pub fn sent(mut self, address: &str, to: &str, body: &str) -> Self {
        let answer = (to.to_owned(), body.to_owned());
        self.pages.insert(address.to_owned(), Ok(answer));
        self
    }

    /// With `fault` at `address`.
    pub fn failing(mut self, address: &str, fault: Fault) -> Self {
        self.pages.insert(address.to_owned(), Err(fault));
        self
    }

    /// The developer that `lead` leads to.
    pub fn find(&self, lead: &Lead) -> Option<Profile> {
        Finder::new(self).find(lead).unwrap()
    }

    /// The addresses it was asked for.
    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }

    /// The pages of `profile`'s accounts.
    pub fn accounts(profile: &Profile) -> Vec<String> {
        let accounts = profile.accounts().iter();
        accounts.map(|it| it.page().to_string()).collect()
    }
}

impl Web for Net {
    fn get(&self, address: &Address, _: u64) -> Result<Answer, Fault> {
        let asked = address.to_string();
        self.asked.lock().unwrap().push(asked.clone());
        match self.pages.get(&asked) {
            Some(Ok((from, body))) => Ok(Answer::new(
                Address::new(from).unwrap(),
                body.clone().into_bytes(),
            )),
            Some(Err(fault)) => Err(fault.clone()),
            None => Err(Fault::Refused(address.host().into(), 404)),
        }
    }
}
