//! Whose hand does what is done in a window.

use gpui::Keystroke;

/// Who presses. The session says so in the order of the input itself, so
/// what an agent did is never taken for the person's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hand {
    /// Real input.
    Person,
    /// Input an agent injected, and all of it until the session says else.
    #[default]
    Agent,
}

impl Hand {
    /// The key that says the input after it is this hand's. No keyboard has
    /// it, and the session names every key it passes on itself.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Person => "derisk-hand-person",
            Self::Agent => "derisk-hand-agent",
        }
    }

    /// The hand `stroke` says is next, if it is such a key.
    pub(crate) fn of(stroke: &Keystroke) -> Option<Self> {
        let hands = [Self::Person, Self::Agent];
        hands.into_iter().find(|hand| hand.key() == stroke.key)
    }
}

#[cfg(test)]
mod tests {
    use gpui::Keystroke;

    use super::Hand;

    #[test]
    fn only_the_marks_name_a_hand() {
        let of = |key: &str| {
            Hand::of(&Keystroke {
                key: key.to_owned(),
                ..Keystroke::default()
            })
        };
        assert_eq!(of(Hand::Agent.key()), Some(Hand::Agent));
        assert_eq!(of(Hand::Person.key()), Some(Hand::Person));
        assert_eq!(of("enter"), None);
    }
}
