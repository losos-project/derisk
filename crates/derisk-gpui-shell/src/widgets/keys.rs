//! Whose keys the column gets.

use gpui::{Context, Subscription, Window};

use super::WidgetsView;
use crate::overlay::Hand;

impl WidgetsView {
    /// Catches the keys that say whose hand is next before a field sees
    /// them.
    pub(super) fn watch_keys(cx: &mut Context<Self>) -> Subscription {
        let this = cx.entity().downgrade();
        cx.intercept_keystrokes(move |event, window, cx| {
            let hand = Hand::of(&event.keystroke);
            let taken = this.update(cx, |this, _| this.now_by(hand, window));
            if taken.unwrap_or_default() {
                cx.stop_propagation();
            }
        })
    }

    /// Whether that was for this window, which every other one sees too.
    fn now_by(&mut self, hand: Option<Hand>, window: &Window) -> bool {
        let ours = self.window == Some(window.window_handle());
        if let Some(hand) = hand.filter(|_| ours) {
            self.hand = hand;
        }
        ours && hand.is_some()
    }
}
