//! The overview's widgets, drawn by GPUI inside the compositor: what is on
//! the plugins' cards, and what the person or an agent did to them.

mod ask;
mod paint;

use derisk_actions::action::Action;
use derisk_gpui_shell::widgets::{Board as Shown, Did, Reply, WidgetsView};
use derisk_keyboard::Output;
use derisk_shell::widgets::Board;
use mcsapi_compositor::KeyInput;
use tracing::warn;

use super::{
    Session,
    overlay::{Key, Link},
};

/// The session's part of the widgets.
#[derive(Default)]
pub(super) struct Layer {
    pub(super) link: Link<WidgetsView>,
    /// The cards, until what a plugin reads changes.
    board: Board,
    shown: Option<Shown>,
    /// Whether a text field has the keyboard.
    typing: bool,
    /// Counts the times the overview was opened.
    opening: u64,
    /// Counts the times the fields lost the keyboard to a press elsewhere.
    blur: u64,
}

impl Session {
    /// Takes what was done to a card, as input of the hand that did it.
    pub(super) fn widgets_reply(&mut self, (hand, did): Reply) {
        if !self.shell.overview_visible() {
            return;
        }
        self.redraw = true;
        match did {
            Did::Pressed(asked) => self.by(hand, |session| {
                let actions = asked.iter().filter_map(|asked| Layer::action(asked));
                session.dispatch(actions.collect());
            }),
            Did::Typing(typing) => self.board.typing = typing,
        }
    }

    /// Gives a key to the text field that has the keyboard. Returns whether
    /// one does; the key that pastes only fetches the text.
    pub(super) fn widgets_key(&mut self, key: &KeyInput) -> bool {
        let key = Key(key);
        let taken = self.board.typing && !key.pastes();
        if taken {
            let hand = self.hand();
            for input in key.inputs() {
                self.board.link.input_by(hand, input);
            }
        }
        taken
    }

    /// Gives such a field what the on-screen keyboard typed. Returns whether
    /// there is one.
    pub(super) fn widgets_typed(&mut self, typed: &Output) -> bool {
        if self.board.typing {
            let hand = self.hand();
            self.board.link.input_by(hand, Key::typed(typed));
        }
        self.board.typing
    }
}

impl Layer {
    /// What a button asks for. `derisk-plugin` let through only JSON objects
    /// whose kind the plugin's manifest lists; one that is not an [`Action`]
    /// does nothing.
    fn action(asked: &str) -> Option<Action> {
        let action = serde_json::from_str(asked);
        action
            .inspect_err(|e| warn!(asked, "widget action refused: {e}"))
            .ok()
    }
}
