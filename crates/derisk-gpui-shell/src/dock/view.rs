//! The dock's state between frames.

use gpui::{Context, Pixels, Window, px};

use super::{Dock, DockView, Reply};
use crate::overlay::{Answers, Overlay};
use derisk_gpui_kit::{
    glyph::Glyphs,
    walk::{Stops, Walk},
};

impl Overlay for DockView {
    type Ask = Dock;
    type Reply = Reply;

    fn name() -> &'static str {
        "dock"
    }

    fn new(answers: Answers<Reply>, _: &mut Context<Self>) -> Self {
        Self {
            dock: None,
            glyphs: Glyphs::default(),
            chosen: None,
            pulled: None,
            stops: Stops::default(),
            walk: None,
            answers,
        }
    }

    fn show(&mut self, dock: Option<Dock>, window: &mut Window, cx: &mut Context<Self>) {
        self.walk.get_or_insert_with(|| Walk::follow(window, cx));
        let of = |dock: &Option<Dock>| dock.as_ref().and_then(|dock| dock.window);
        if of(&dock) != of(&self.dock) {
            self.chosen = None;
        }
        self.dock = dock;
        // Menus that stand side by side open at the first one.
        let standing = self.dock.as_ref().is_some_and(Dock::is_standing);
        if self.is_open() && standing && self.chosen.is_none() {
            self.choose(Some(0));
        }
        cx.notify();
    }
}

impl DockView {
    /// How far a press moves up or down to pull the actions or fold them.
    const fn pull() -> Pixels {
        px(16.0)
    }

    pub(super) fn reply(&self, reply: Reply) {
        (self.answers)(reply);
    }

    /// Whether the actions are pulled up.
    pub(super) fn is_open(&self) -> bool {
        self.dock.as_ref().is_some_and(Dock::is_open)
    }

    /// Pulls the actions up or folds them.
    pub(super) fn open(&self, open: bool) {
        self.reply(Reply::Open(open));
    }

    /// Shows the entries of one menu, or of none.
    pub(super) fn choose(&mut self, menu: Option<usize>) {
        self.chosen = menu;
        let Some(dock) = &self.dock else {
            return;
        };
        let menu = menu.and_then(|index| dock.menus.get(index));
        if let (Some(window), Some(menu)) = (dock.window, menu) {
            self.reply(Reply::Opens {
                window,
                title: menu.title.clone(),
            });
        }
    }

    /// Presses the title of one of the menus that stand side by side.
    pub(super) fn press_title(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.is_open() && self.chosen == Some(index) {
            self.reply(Reply::Open(false));
            return;
        }
        self.choose(Some(index));
        self.reply(Reply::Open(true));
        cx.notify();
    }

    /// A press at `height` that may become a pull.
    pub(super) const fn grab(&mut self, height: Pixels) {
        self.pulled = Some(height);
    }

    /// The press moved to `height`. Up pulls the actions up and down folds
    /// them, once for each press.
    pub(super) fn drag(&mut self, height: Pixels) {
        let Some(from) = self.pulled else {
            return;
        };
        let up = from - height;
        if up.abs() < Self::pull() {
            return;
        }
        self.pulled = None;
        let (open, has_menus) = (up > px(0.0), self.has_menus());
        if open != self.is_open() && has_menus {
            self.open(open);
        }
    }

    /// The press ended. Returns whether it had not moved far.
    pub(super) const fn release(&mut self) -> bool {
        self.pulled.take().is_some()
    }

    fn has_menus(&self) -> bool {
        self.dock
            .as_ref()
            .is_some_and(|dock| !dock.menus.is_empty())
    }
}
