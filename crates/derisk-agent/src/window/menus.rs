//! The Agent's menus, the key that does the same, and what they do.

use derisk_agent_core::questions::AppSetup;
use derisk_gpui_kit::{RightClick, RightClicked, frame::Frame, menus::Menus};
use derisk_words::t;
use gpui::{App, Context, Div, KeyBinding, actions, div, prelude::*};
use mcsapi_components_gpui::{Menu, MenuBar, MenuItem};

use super::{Agent, Page};

actions!(
    agent,
    [
        /// Starts a chat.
        NewChat,
        /// Sets up a new project.
        NewProject,
        /// Makes a routine.
        NewRoutine,
        /// Stops what the open chat is doing.
        Stop,
        /// Deletes the open chat.
        DeleteChat,
    ]
);

impl Agent {
    pub(super) fn bind_keys(cx: &mut App) {
        let new = KeyBinding::new("ctrl-n", NewChat, Some("Agent"));
        Menus::bind_keys(cx, [new]);
    }

    pub(super) fn menus(&self, cx: &App) -> MenuBar {
        let file = [
            MenuItem::action(t!("New chat"), NewChat),
            MenuItem::action(t!("New project"), NewProject),
            MenuItem::action(t!("New routine"), NewRoutine),
        ];
        MenuBar::new([
            Menu::new(t!("File")).items(self.sidebar.menu(file)),
            Menu::new(t!("Edit")).items(Menus::text_items(cx)),
            Menu::new(t!("Control")).items(self.chat_items()),
        ])
    }

    fn chat_items(&self) -> [MenuItem; 3] {
        let runs = match &self.page {
            Page::Chat(id) => Some(self.turns.contains_key(id)),
            _ => None,
        };
        [
            MenuItem::action(t!("Stop"), Stop).disabled(runs != Some(true)),
            MenuItem::separator(),
            MenuItem::action(t!("Delete"), DeleteChat).disabled(runs != Some(false)),
        ]
    }

    /// The window's root, which does what the menus and their key say.
    pub(super) fn root(&self, cx: &mut Context<Self>) -> Div {
        Frame::root(cx)
            .key_context("Agent")
            // It has no size: a click beside the composer leaves the
            // keyboard there.
            .child(div().track_focus(&self.focus))
            .on_action(cx.listener(|this, _: &NewChat, _, cx| this.new_chat(cx)))
            .on_action(cx.listener(|this, _: &NewProject, _, cx| {
                this.open_setup(AppSetup::default(), None, cx);
            }))
            .on_action(cx.listener(|this, _: &NewRoutine, _, cx| this.new_routine(cx)))
            .on_action(cx.listener(|this, _: &Stop, _, cx| this.stop(cx)))
            .on_action(cx.listener(|this, _: &DeleteChat, _, cx| {
                if let Page::Chat(id) = this.page.clone() {
                    this.delete_chat(&id, cx);
                }
            }))
    }

    /// Opens the page a chat starts on.
    pub(super) fn new_chat(&mut self, cx: &mut Context<Self>) {
        self.page = Page::NewChat;
        self.show_center();
        cx.notify();
    }

    /// Stops what the open chat is doing.
    pub(super) fn stop(&mut self, cx: &mut Context<Self>) {
        if let Page::Chat(id) = &self.page
            && let Some(turn) = self.turns.get_mut(id)
        {
            turn.stop();
        }
        cx.notify();
    }

    pub(super) fn delete_chat(&mut self, id: &str, cx: &mut Context<Self>) {
        let result = self.store.delete_chat(id);
        self.report(result);
        self.reload();
        self.page = Page::NewChat;
        cx.notify();
    }
}

impl RightClicked for Agent {
    fn right_click(&mut self) -> &mut RightClick {
        &mut self.right_click
    }

    fn right_click_items(&mut self, _: &App) -> Vec<MenuItem> {
        let new = [
            MenuItem::action(t!("New chat"), NewChat),
            MenuItem::separator(),
        ];
        new.into_iter().chain(self.chat_items()).collect()
    }
}
