//! The left column's rows of the open project's chats.

use derisk_words::t;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _,
    Styled as _, div,
};

use super::{Agent, Page, Pane, nav::Nav};

impl Agent {
    fn open_chat(&mut self, id: &str, cx: &mut Context<Self>) {
        self.page = Page::Chat(id.to_owned());
        self.pane = Pane::Center;
        self.scroll_to_end();
        cx.notify();
    }

    pub(super) fn chat_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let chats: Vec<_> = self
            .chats
            .iter()
            .filter(|chat| Some(&chat.project_id) == self.project_id.as_ref())
            .collect();
        if chats.is_empty() {
            return vec![
                Nav::small_note(cx, t!("No chats in this project yet.")).into_any_element(),
            ];
        }
        chats
            .into_iter()
            .enumerate()
            .map(|(index, chat)| {
                let id = chat.id.clone();
                let selected = self.page == Page::Chat(id.clone());
                let running = self.turns.contains_key(&id).then_some("●");
                let icon = if chat.routine_id.is_some() {
                    "view-refresh"
                } else {
                    "view-conversation-balloon"
                };
                let clicked = id.clone();
                let row = Nav::item(
                    cx,
                    ("chat", index),
                    selected,
                    self.glyphs.entry(icon, cx),
                    &chat.title,
                    running,
                    cx.listener(move |this, _, _, cx| this.open_chat(&id, cx)),
                );
                // Its menu is for the open chat, so it opens this one.
                let open = cx.listener(move |this, _: &_, _, cx| this.open_chat(&clicked, cx));
                let row = div().flex_none().child(row);
                row.on_mouse_down(MouseButton::Right, open)
                    .into_any_element()
            })
            .collect()
    }
}
