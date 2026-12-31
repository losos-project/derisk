//! Painting the GPUI bar's windows and giving them the pointer.

use derisk_gpui_shell::overlay::Title;
use derisk_nearest::Nearest;
use mcsapi_compositor::{
    GpuiPictures,
    canvas::{Canvas, Color32, Order, Pos2, Rect, Vec2},
    smithay_gpui::Request,
};

use crate::Session;

use super::input::{Placed, Pointer, Tell};

impl Session {
    /// Keeps what the bar app drew, to paint it.
    pub(crate) fn bar_pictures(&mut self, pictures: &GpuiPictures) {
        self.bar.handle = Some(pictures.handle.clone());
        let mut windows = pictures.windows.clone();
        windows.retain(|picture| !picture.title.starts_with(Title::PREFIX));
        windows.sort_by_key(|picture| picture.window.0);
        let root = windows.iter().find(|picture| picture.popup.is_none());
        self.bar.root = root.map(|picture| picture.window);
        let mut placed: Vec<Placed> = Vec::new();
        for picture in windows {
            let rect = match picture.popup {
                None => self
                    .ui
                    .bar_rect()
                    .map(|bar| Rect::from_min_size(bar.min, picture.size)),
                Some(popup) => placed
                    .iter()
                    .find(|placed| placed.window == popup.parent)
                    .map(|parent| self.bar_menu(parent, Vec2::new(popup.x, popup.y), picture.size)),
            };
            placed.extend(rect.map(|rect| Placed {
                window: picture.window,
                rect,
                grab: picture.popup.is_some_and(|popup| popup.grab),
            }));
        }
        self.bar.textures = pictures
            .windows
            .iter()
            .map(|p| (p.window, p.texture))
            .collect();
        self.bar.placed = placed;
    }

    /// Where a menu of `size` goes that hangs `off` from the corner of
    /// `parent`: on the screen, and above a bar that has no room below.
    fn bar_menu(&self, parent: &Placed, off: Vec2, size: Vec2) -> Rect {
        let screen = Vec2::new(self.output.0.nearest(), self.output.1.nearest());
        let mut at = parent.rect.min + off;
        if at.y + size.y > screen.y {
            at.y = if parent.grab {
                screen.y - size.y
            } else {
                parent.rect.top() - size.y
            };
        }
        let at = Pos2::new(at.x.min(screen.x - size.x).max(0.0), at.y.max(0.0));
        Rect::from_min_size(at, size)
    }

    /// Tells the bar app what to show, paints its windows, and gives it the
    /// pointer. Called with the chrome, every frame.
    pub(crate) fn bar_chrome(&mut self, canvas: &Canvas) {
        if self.shell.palette_visible() {
            self.bar_leave();
        }
        let menus = self.bar.placed.iter().any(|placed| placed.grab);
        self.ui.hold_bar(menus || self.bar.keys);
        if self.shell.external_bar {
            self.bar.placed.clear();
            return;
        }
        let held = self.bar.feed.tray_generation();
        let mut bar = self.shell.bar(Some(held));
        bar.agent_unseen(self.ui.agent_unseen(&self.shell));
        let screen = Vec2::new(self.output.0.nearest(), self.output.1.nearest());
        bar.seen = self.ui.bar_seen(&self.wallpaper, screen);
        self.bar.feed.store(bar);
        self.bar_resize(canvas.scale());
        // It slides, and the picture with it.
        match (self.ui.bar_rect(), self.bar.placed.first_mut()) {
            (Some(bar), Some(root)) => root.rect = Rect::from_min_size(bar.min, root.rect.size()),
            (None, _) => self.bar.placed.clear(),
            (_, None) => {}
        }
        let tint = self.ui.bar_tint();
        for (index, placed) in self.bar.placed.iter().enumerate() {
            if let Some((_, texture)) = self.bar.textures.iter().find(|(w, _)| *w == placed.window)
            {
                // The bar's own window fades with the bar; its menus do not.
                let tint = if index == 0 { tint } else { Color32::WHITE };
                canvas
                    .painter(Order::Background)
                    .image(*texture, placed.rect, Rect::WHOLE, tint);
            }
        }
        // A dialog or a guide over the desktop has the pointer, and the
        // login's animation while it runs.
        let busy = self.sheet_up() || self.guide_up() || !self.startup_done();
        let pointer = if busy {
            Pointer::default()
        } else {
            Pointer::of(&canvas.frame())
        };
        if !pointer.pressed.is_empty() {
            self.bar_leave();
        }
        let Some(handle) = &self.bar.handle else {
            return;
        };
        for tell in self.bar.router.route(&self.bar.placed, &pointer) {
            handle.send(match tell {
                Tell::Input(window, input) => Request::Input { window, input },
                Tell::Close(window) => Request::Close(window),
            });
        }
    }

    /// Makes the bar's window as wide as the output, at its scale.
    fn bar_resize(&mut self, scale: f32) {
        let key = (self.output.0, self.shell.profile().top_bar, scale.to_bits());
        let (Some(handle), Some(window)) = (&self.bar.handle, self.bar.root) else {
            return;
        };
        if self.bar.sized != Some(key) {
            self.bar.sized = Some(key);
            handle.send(Request::Resize {
                window,
                width: self.output.0.nearest(),
                height: self.shell.profile().top_bar.nearest(),
                scale,
            });
        }
    }
}
