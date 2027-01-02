//! The bar along the bottom of a narrow screen: what it shows and what the
//! person did to it. GPUI draws it.

mod keys;
mod paint;
mod swipe;

use std::sync::mpsc;

use derisk_bar::Press;
use derisk_gpui_shell::dock::{Dock, DockView, Over, Reply, Sizes};
use derisk_nearest::Nearest;
use derisk_shell::shell::Dock as Place;

use super::{Session, overlay::Link};

/// The session's part of it.
#[derive(Default)]
pub(super) struct Layer {
    link: Link<DockView>,
    /// What the window was last told to show.
    shown: Option<Dock>,
}

impl Layer {
    /// The way to the window that GPUI draws.
    pub(super) const fn link(&mut self) -> &mut Link<DockView> {
        &mut self.link
    }
}

impl Session {
    /// The most of the screen that the dock takes with the actions pulled up.
    const fn dock_most() -> f32 {
        0.6
    }

    /// What the dock shows now, where there is one.
    fn dock_now(&self) -> Option<Dock> {
        let place = self.shell.dock().filter(|_| !self.shell.bars_away())?;
        let length = |pixels: i32| -> f32 { pixels.nearest() };
        let screen = self.shell.output().size;
        let sizes = Sizes::new(
            length(screen.w),
            (length(place.buttons()), length(place.actions())),
            (length(screen.h) * Self::dock_most()).round(),
        );
        let over = if self.shell.actions_open() {
            Over::Actions
        } else if self.shell.palette_visible() {
            Over::Search
        } else if self.shell.overview_visible() {
            Over::Overview
        } else {
            Over::Nothing
        };
        let dock = Dock::new(sizes, over);
        let Some(window) = self.shell.focused() else {
            return Some(dock);
        };
        let menus = self.shell.actions();
        let standing = menus.len() <= Place::most_standing();
        Some(dock.of(window.get(), menus, standing))
    }

    /// Tells the window what to show, when that is something else.
    fn dock_ask(&mut self) {
        let dock = self.dock_now();
        if dock != self.dock.shown {
            self.dock.link.show(dock.clone());
            self.dock.shown = dock;
        }
    }

    /// Does what was pressed in it.
    pub(super) fn dock_reply(&mut self, reply: Reply) {
        self.redraw = true;
        match reply {
            Reply::Overview => self.bar_pressed(Press::Overview),
            Reply::Search => self.bar_pressed(Press::Search),
            Reply::Open(open) => self.shell.open_actions(open),
            Reply::Opens { window, title } => {
                // What its app puts in it arrives like any other change.
                let (ready, _) = mpsc::channel();
                self.menu_opens(window, title, ready);
            }
            Reply::Pick { window, item } => {
                self.shell.open_actions(false);
                self.bar_pressed(Press::Menu { window, item });
            }
        }
    }
}
