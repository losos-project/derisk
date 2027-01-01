//! The phones as Settings shows them.

use super::{Book, Call};
use crate::{Phone, Standing};

impl Book {
    /// Every phone, the paired ones first, each group by name.
    #[must_use]
    pub fn phones(&self) -> Vec<Phone> {
        let known = self.paired.names().map(|(id, name)| {
            let standing = match self.calls.get(id) {
                Some(Call::Connected(_)) => Standing::Connected,
                _ => Standing::Away,
            };
            Phone::new(id.to_owned(), name.to_owned(), standing)
        });
        let others = self.near.iter().filter(|(id, _)| !self.paired.has(id));
        let others = others.map(|(id, near)| {
            let standing = match self.calls.get(id) {
                Some(Call::Pairing) => Standing::Asking(String::new()),
                Some(Call::Asking(code, _)) => Standing::Asking(code.clone()),
                Some(Call::Refused) => Standing::Refused,
                Some(Call::Connected(_)) | None => Standing::Near,
            };
            Phone::new(id.clone(), near.name().to_owned(), standing)
        });
        let mut phones: Vec<Phone> = known.chain(others).collect();
        phones.sort_by_cached_key(|phone| (!phone.paired(), phone.name().to_lowercase()));
        phones
    }
}
