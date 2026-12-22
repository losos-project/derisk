//! Apps' notifications, drawn by GPUI inside the session's compositor.
//!
//! The cards are drawn under each other in one window, without gaps. Its
//! title says where each one is ([`Slot`](crate::overlay::Slot)), and the session paints them one
//! by one, in the corner of the screen they glide and fade in.

mod render;
mod view;

pub use view::CardsView;

/// A button on a card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    /// What the app calls it.
    pub key: String,
    /// What it reads.
    pub label: String,
}

/// One notification.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Card {
    /// Its number.
    pub id: u32,
    /// Who sent it.
    pub app: String,
    /// The heading.
    pub summary: String,
    /// The text, cut to a few lines.
    pub body: String,
    /// How far along something is, in percent.
    pub percent: Option<u8>,
    /// The buttons.
    pub actions: Vec<Action>,
    /// Whether a click on the card itself does something.
    pub opens: bool,
}

impl Card {
    /// What it is called: the first there is of its heading, its text and
    /// who sent it.
    #[must_use]
    pub fn name(&self) -> &str {
        let names = [&self.summary, &self.body, &self.app];
        names.into_iter().find(|n| !n.is_empty()).map_or("", |n| n)
    }
}

/// What is shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cards {
    /// How wide the cards are.
    pub width: f32,
    /// Newest first.
    pub list: Vec<Card>,
}

/// What the person did to a card, by its number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Pressed the button with this key.
    Action(u32, String),
    /// Clicked the card itself.
    Open(u32),
    /// Pressed the card's ×.
    Dismiss(u32),
}

#[cfg(test)]
mod tests {
    use super::Card;

    #[test]
    fn a_card_is_called_by_the_first_thing_it_has() {
        let mut card = Card {
            app: "Danube".into(),
            ..Card::default()
        };
        assert_eq!(card.name(), "Danube");
        card.body = "12 MB of 30 MB".into();
        assert_eq!(card.name(), "12 MB of 30 MB");
        card.summary = "report.pdf".into();
        assert_eq!(card.name(), "report.pdf");
    }
}
