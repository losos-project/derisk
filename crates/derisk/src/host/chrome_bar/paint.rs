//! Painting the GPUI bar's windows and giving them the pointer.

use mcsapi_compositor::{
    GpuiPictures,
    egui::{self, Rect, pos2},
    smithay_gpui::{Button, Request},
};

use crate::host::Session;

use super::input::{Placed, Pointer, Tell};

impl Session {
    /// Keeps what the bar app drew, to paint it.
    pub(in crate::host) fn bar_pictures(&mut self, pictures: &GpuiPictures) {
        self.bar.handle = Some(pictures.handle.clone());
        let output = self.output.0 as f32;
        let mut windows = pictures.windows.clone();
        windows.sort_by_key(|picture| picture.window.0);
        let mut placed: Vec<Placed> = Vec::new();
        for picture in windows {
            let origin = match picture.popup {
                None => self
                    .ui
                    .gpui_bar_picture()
                    .map_or(pos2(0.0, 0.0), |(rect, _)| rect.min),
                Some(popup) => {
                    let Some(parent) = placed.iter().find(|w| w.window == popup.parent) else {
                        continue;
                    };
                    let x = (parent.rect.min.x + popup.x).min(output - picture.size.x);
                    pos2(x.max(0.0), (parent.rect.min.y + popup.y).max(0.0))
                }
            };
            placed.push(Placed {
                window: picture.window,
                rect: Rect::from_min_size(origin, picture.size),
                grab: picture.popup.is_some_and(|popup| popup.grab),
            });
        }
        self.bar.textures = pictures
            .windows
            .iter()
            .map(|p| (p.window, p.texture))
            .collect();
        self.bar.placed = placed;
    }

    /// Tells the bar app what to show, paints its windows, and gives it the
    /// pointer. Called with the chrome, every frame.
    pub(in crate::host) fn bar_chrome(&mut self, ui: &egui::Ui) {
        let active = self.gpui_bar();
        if active != self.bar.reserved {
            self.bar.reserved = active;
            self.apply_output();
        }
        let strip = Rect::from_min_size(
            pos2(0.0, 0.0),
            egui::vec2(self.output.0 as f32, self.bar_height() as f32),
        );
        self.ui.set_gpui_bar(active.then_some(strip));
        if !active {
            self.bar.placed.clear();
            return;
        }
        let held = self.bar.feed.tray_generation();
        let mut bar = self.shell.bar(Some(held));
        bar.agent_unseen(self.ui.agent_unseen(&self.shell));
        self.bar.feed.store(bar);
        self.bar_resize(ui.ctx().pixels_per_point());
        let tint = self.ui.gpui_bar_picture().map(|(_, tint)| tint);
        for (index, placed) in self.bar.placed.iter().enumerate() {
            let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            if let Some((_, texture)) = self.bar.textures.iter().find(|(w, _)| *w == placed.window)
            {
                // The bar's own window fades with the bar; its menus do not.
                let tint = tint.filter(|_| index == 0).unwrap_or(egui::Color32::WHITE);
                ui.painter().image(*texture, placed.rect, full, tint);
            }
        }
        let pointer = ui.input(Self::bar_pointer);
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
        let key = (self.output.0, self.bar_height(), scale.to_bits());
        let (Some(handle), Some(root)) = (&self.bar.handle, self.bar.placed.first()) else {
            return;
        };
        if self.bar.sized != Some(key) {
            self.bar.sized = Some(key);
            handle.send(Request::Resize {
                window: root.window,
                width: self.output.0 as f32,
                height: self.bar_height() as f32,
                scale,
            });
        }
    }

    fn bar_pointer(input: &egui::InputState) -> Pointer {
        let buttons = [
            (egui::PointerButton::Primary, Button::Left),
            (egui::PointerButton::Secondary, Button::Right),
            (egui::PointerButton::Middle, Button::Middle),
        ];
        let taken = |changed: fn(&egui::PointerState, egui::PointerButton) -> bool| {
            buttons
                .iter()
                .filter(|(held, _)| changed(&input.pointer, *held))
                .map(|(_, button)| *button)
                .collect()
        };
        Pointer {
            at: input.pointer.latest_pos(),
            pressed: taken(egui::PointerState::button_pressed),
            released: taken(egui::PointerState::button_released),
            scroll: (input.smooth_scroll_delta.x, input.smooth_scroll_delta.y),
        }
    }
}
