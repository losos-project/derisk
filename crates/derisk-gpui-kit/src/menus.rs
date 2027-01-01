//! What an app with menus needs besides them: their keys, the keyboard for
//! whoever does what they say, and the items every text field has.

use derisk_words::t;
use gpui::{App, Context, FocusHandle, KeyBinding, MenuItem, Subscription, Window};

/// Namespace of what apps with a `MenuBar` share.
#[derive(Clone, Copy, Debug)]
pub struct Menus;

impl Menus {
    /// Binds the keys of an app's menus, once for all of its windows: those
    /// that are bound already are left as they are.
    pub fn bind_keys(cx: &mut App, keys: impl IntoIterator<Item = KeyBinding>) {
        let bound = cx.key_bindings();
        let new = keys.into_iter().filter(|key| {
            let bound = bound.borrow();
            let mut same = bound.bindings_for_action(key.action());
            !same.any(|other| {
                other.keystrokes() == key.keystrokes() && other.predicate() == key.predicate()
            })
        });
        let new: Vec<_> = new.collect();
        cx.bind_keys(new);
    }

    /// Gives `home` the keyboard, now and whenever nothing in the window has
    /// it: an action only reaches what is around the keyboard. Kept for as
    /// long as what this returns is.
    pub fn keep_keyboard<V: 'static>(
        home: FocusHandle,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> Subscription {
        window.focus(&home, cx);
        cx.on_focus_lost(window, move |_, window, cx| {
            window.focus(&home, cx);
            // This runs while the window is drawn, which draws nothing again
            // by itself, and typing only reaches a field that was drawn.
            cx.defer_in(window, |_, window, _| window.refresh());
        })
    }

    /// What a text field does with its text, for the menu of an app whose
    /// main part is one. They go to the field that has the keyboard.
    #[must_use]
    pub fn text_items(cx: &App) -> Vec<MenuItem> {
        let items = [
            (t!("Cut"), "mcsapi_text_input::Cut"),
            (t!("Copy"), "mcsapi_text_input::Copy"),
            (t!("Paste"), "mcsapi_text_input::Paste"),
            (t!("Select all"), "mcsapi_text_input::SelectAll"),
        ];
        let items = items.into_iter().filter_map(|(name, action)| {
            let action = cx.build_action(action, None).ok()?;
            Some(MenuItem::Action {
                name: name.into(),
                action,
                os_action: None,
                checked: false,
                disabled: false,
            })
        });
        items.collect()
    }
}
