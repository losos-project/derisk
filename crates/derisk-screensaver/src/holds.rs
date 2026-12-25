//! Which apps want the screen on.

use std::collections::HashMap;

/// How many one program may have. The portal has those of every Flatpak app.
const MOST: usize = 256;

/// The requests that hold, by number, each with its app's name on the bus.
#[derive(Default)]
pub(super) struct Holds {
    last: u32,
    held: HashMap<u32, String>,
}

impl Holds {
    /// Adds a request of `owner`'s and returns its number, never zero, which
    /// apps take for no request. `None` when it has too many.
    pub(super) fn add(&mut self, owner: &str) -> Option<u32> {
        if self.held.values().filter(|o| *o == owner).count() >= MOST {
            return None;
        }
        loop {
            self.last = self.last.checked_add(1).unwrap_or(1);
            if !self.held.contains_key(&self.last) {
                break;
            }
        }
        self.held.insert(self.last, owner.to_owned());
        Some(self.last)
    }

    /// Ends request `cookie`, if `owner` made it.
    pub(super) fn release(&mut self, cookie: u32, owner: &str) {
        if self.held.get(&cookie).is_some_and(|o| o == owner) {
            self.held.remove(&cookie);
        }
    }

    /// Ends every request of `owner`'s, which left the bus.
    pub(super) fn gone(&mut self, owner: &str) {
        self.held.retain(|_, o| o != owner);
    }

    /// Whether anyone wants the screen on.
    pub(super) fn any(&self) -> bool {
        !self.held.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_its_app_ends_a_request() {
        let mut holds = Holds::default();
        let cookie = holds.add(":1.5").unwrap();
        assert_ne!(cookie, 0);
        holds.release(cookie, ":1.6");
        assert!(holds.any());
        holds.release(cookie, ":1.5");
        assert!(!holds.any());
    }

    #[test]
    fn an_app_that_leaves_asks_for_nothing() {
        let mut holds = Holds::default();
        holds.add(":1.5");
        holds.add(":1.5");
        let other = holds.add(":1.6").unwrap();
        holds.gone(":1.5");
        assert!(holds.any());
        holds.release(other, ":1.6");
        assert!(!holds.any());
    }

    #[test]
    fn numbers_start_again_after_the_last() {
        let mut holds = Holds {
            last: u32::MAX - 1,
            ..Holds::default()
        };
        assert_eq!(holds.add(":1.5"), Some(u32::MAX));
        assert_eq!(holds.add(":1.5"), Some(1));
        assert_eq!(holds.add(":1.5"), Some(2));
    }

    #[test]
    fn one_program_has_only_so_many() {
        let mut holds = Holds::default();
        assert!((0..MOST).all(|_| holds.add(":1.5").is_some()));
        assert_eq!(holds.add(":1.5"), None);
        assert!(holds.add(":1.6").is_some());
    }
}
