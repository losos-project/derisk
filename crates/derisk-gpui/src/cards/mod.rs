//! Apps' notifications, drawn by GPUI inside the session's compositor.
//!
//! The cards are drawn under each other in one window, without gaps. Its
//! title says where each one is ([`Slot`]), and the session paints them one
//! by one, in the corner of the screen they glide and fade in.

mod render;
mod slot;
mod view;

pub use slot::Slot;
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
