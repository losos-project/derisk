//! Input on its way to the palette's window.

use derisk::keyboard::Output;
use derisk_gpui::palette::Hand;
use mcsapi_compositor::{KeyInput, KeyRoute, smithay_gpui::Input};

use super::Layer;
use crate::host::{Session, overlay::Key};

impl Session {
    /// Whose input this is.
    pub(super) fn hand(&self) -> Hand {
        if self.shell.untrusted() {
            Hand::Agent
        } else {
            Hand::Person
        }
    }

    /// Gives a key to the palette.
    pub(in crate::host) fn palette_key(&mut self, key: &KeyInput) -> KeyRoute {
        let key = Key(key);
        if key.pastes() {
            return KeyRoute::Chrome;
        }
        let hand = self.hand();
        for input in key.inputs() {
            self.palette.input(input, hand);
        }
        KeyRoute::Consume
    }

    /// Gives what the on-screen keyboard typed to the palette. Returns
    /// whether it is open.
    pub(in crate::host) fn palette_typed(&mut self, typed: &Output) -> bool {
        let open = self.shell.palette_visible();
        if open {
            let hand = self.hand();
            self.palette.input(Key::typed(typed), hand);
        }
        open
    }
}

impl Layer {
    /// Sends one input event of `hand` to the window, or keeps it until the
    /// window has the field ready.
    pub(super) fn input(&mut self, input: Input, hand: Hand) {
        if self.early.is_empty() && self.ready() {
            self.mark(hand);
            self.link.input(input);
        } else {
            self.early.push((input, hand));
        }
    }

    /// Sends what waited for the window.
    pub(super) fn catch_up(&mut self) {
        if self.ready() {
            for (input, hand) in std::mem::take(&mut self.early) {
                self.mark(hand);
                self.link.input(input);
            }
        }
    }

    /// Tells the window whose the input after this is, when that changed. It
    /// goes the way of the input itself, so it cannot be overtaken.
    pub(super) fn mark(&mut self, hand: Hand) {
        if self.hand.replace(hand) != Some(hand) {
            self.link.input(Key::press(hand.key()));
        }
    }
}
