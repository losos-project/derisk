//! Where parts of the chrome were drawn last frame, for the pointer and the
//! tour, and what the person did to a notification card.

use mcsapi_canvas::Rect;

use super::ShellUi;
use crate::tutorial::Target;

impl ShellUi {
    /// Where the top bar's search button was drawn last frame.
    #[must_use]
    pub fn search_rect(&self) -> Option<Rect> {
        self.search_rect
    }

    /// What a step of the tour points at.
    #[must_use]
    pub fn tour_target(&self, target: Target) -> Option<Rect> {
        match target {
            Target::Nothing => return None,
            Target::TopBar | Target::WindowControls => None,
            Target::Search => self.search_rect,
            Target::Overview => self.overview_rect,
            Target::Buttons => self.buttons_rect(),
        }
        .or(self.bar.rect)
    }

    /// From the overview's button to as far right of the search's.
    fn buttons_rect(&self) -> Option<Rect> {
        let (left, middle) = (self.overview_rect?, self.search_rect?);
        let right = middle.translate(middle.min - left.min);
        Some(left.union(right))
    }

    /// Notes where the notification cards are.
    pub fn set_notification_rects(&mut self, rects: Vec<Rect>) {
        self.notification_rects = rects;
    }

    /// Where the notification cards are. Hosts give them the pointer, so a
    /// click on a card never reaches the window under it.
    #[must_use]
    pub fn notification_rects(&self) -> &[Rect] {
        &self.notification_rects
    }
}

/// What the person did to a notification card this frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotificationInput {
    /// Pressed a button, or clicked the card for its `default` action: the
    /// notification and the action's key.
    Action(u32, String),
    /// Pressed the card's ×.
    Dismiss(u32),
    /// The pointer rests on the card.
    Hover(u32),
}
