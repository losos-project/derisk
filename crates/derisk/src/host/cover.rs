//! The privacy display's cover: painted here at once, with GPUI's words on
//! it as soon as they are drawn.

use derisk::{
    animation::{ease, f},
    motion,
    privacy_display::Area,
    ui::to_rect,
};
use derisk_gpui::cover::{Cover, CoverView, ShowAnyway};
use mcsapi_compositor::{
    GpuiPicture,
    egui::{
        self, Color32, Id, Order, Rect, Sense, Stroke, StrokeKind, epaint::RectShape, pos2, vec2,
    },
};

use super::{
    Session,
    chrome_bar::input::{Placed, Pointer},
    overlay::Link,
};

/// The session's part of it.
#[derive(Default)]
pub(super) struct Layer {
    pub(super) link: Link<CoverView>,
    /// What the window was last told to say.
    shown: Option<Cover>,
}

impl Layer {
    /// How round the card is.
    const RADIUS: f32 = 12.0;
    /// How wide it is, where the screen has room.
    const WIDTH: f32 = 360.0;
    /// How far above the middle of the screen it starts.
    const UP: f32 = 80.0;

    /// Says what to write on the cover, when that changed.
    fn ask(&mut self, area: Option<Area>, screen: Rect) {
        let width = (screen.width() - 32.0).min(Self::WIDTH) - 2.0;
        let cover = area.map(|area| match area {
            Area::Screen => Cover::Screen(width as u16),
            Area::Notifications => Cover::Notifications,
        });
        if self.shown != cover {
            self.link.show(cover);
            self.shown = cover;
        }
    }

    /// The picture of what it says now.
    fn ready(&self) -> Option<GpuiPicture> {
        let title = CoverView::title(self.shown?);
        let picture = self.link.picture();
        picture.filter(|picture| picture.title == title).cloned()
    }
}

impl Session {
    /// Covers what [`derisk::Shell::privacy_cover`] says someone else may
    /// be looking at. Called with the chrome, every frame.
    pub(super) fn cover_chrome(&mut self, ui: &egui::Ui) {
        let screen = to_rect(self.shell.output());
        self.cover.ask(self.shell.privacy_cover, screen);
        let Some(area) = self.shell.privacy_cover else {
            return;
        };
        let ctx = ui.ctx();
        let id = Id::new("derisk-privacy-cover");
        let shown = motion::appear(ctx, id, 0.0, f(8), ease::OUT);
        let picture = self.cover.ready();
        // One area for the sheet and the card on it, so the card is always
        // drawn over its sheet.
        egui::Area::new(id)
            .order(Order::Debug)
            .fixed_pos(screen.min)
            .constrain(false)
            .interactable(area == Area::Screen)
            .show(ctx, |ui| match area {
                Area::Screen => self.cover_screen(ui, screen, picture, shown),
                Area::Notifications => self.cover_cards(ui, picture, shown),
            });
    }

    /// Covers everything, and gives the card on it the person's pointer.
    fn cover_screen(
        &mut self,
        ui: &egui::Ui,
        screen: Rect,
        picture: Option<GpuiPicture>,
        shown: f32,
    ) {
        // Nothing under the sheet takes a click while it shows.
        ui.interact(screen, Id::new("derisk-privacy-sheet"), Sense::click());
        let sheet = self.ui.theme.background.to_opaque();
        let painter = ui.painter();
        painter.rect_filled(screen, 0, sheet.gamma_multiply(shown));
        let Some(picture) = picture else {
            return;
        };
        let middle = screen.center();
        let min = middle - vec2(picture.size.x / 2.0, Layer::UP - 1.0);
        let rect = Rect::from_min_size(min.round(), picture.size);
        Self::cover_paint(painter, rect, &picture, Layer::RADIUS, shown);
        let line = Stroke::new(1.0, self.ui.theme.border.gamma_multiply(shown));
        painter.rect_stroke(rect, Layer::RADIUS, line, StrokeKind::Outside);
        // An agent may not uncover the screen.
        let pointer = if self.shell.synthetic_input() {
            Pointer::default()
        } else {
            ui.input(Pointer::of)
        };
        let placed = Placed {
            window: picture.window,
            rect,
            grab: false,
        };
        let scale = ui.ctx().pixels_per_point();
        self.cover.link.point(scale, placed, &pointer);
    }

    /// Covers each pop-up's card, at its corners; the rest of the screen
    /// stays as it is.
    fn cover_cards(&mut self, ui: &egui::Ui, picture: Option<GpuiPicture>, shown: f32) {
        let painter = ui.painter();
        let radius = self.ui.tokens.radius;
        let sheet = self.ui.theme.background.to_opaque().gamma_multiply(shown);
        let line = Stroke::new(1.0, self.ui.theme.border.gamma_multiply(shown));
        for &rect in self.ui.notification_rects() {
            painter.rect_filled(rect, radius, sheet);
            painter.rect_stroke(rect, radius, line, StrokeKind::Inside);
            if let Some(picture) = &picture {
                let min = rect.center() - picture.size / 2.0;
                let words = Rect::from_min_size(min.round(), picture.size);
                Self::cover_paint(painter, words, picture, 0.0, shown);
            }
        }
        if let Some(picture) = picture {
            let placed = Placed {
                window: picture.window,
                rect: Rect::from_min_size(pos2(0.0, 0.0), picture.size),
                grab: false,
            };
            let scale = ui.ctx().pixels_per_point();
            self.cover.link.point(scale, placed, &Pointer::default());
        }
    }

    fn cover_paint(
        painter: &egui::Painter,
        rect: Rect,
        picture: &GpuiPicture,
        radius: f32,
        shown: f32,
    ) {
        let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        let tint = Color32::WHITE.gamma_multiply(shown);
        let shape = RectShape::filled(rect, radius, tint);
        painter.add(shape.with_texture(picture.texture, full));
    }

    /// Uncovers the screen, unless that happened already.
    pub(super) fn cover_reply(&mut self, _: ShowAnyway) {
        if self.shell.privacy_cover == Some(Area::Screen) {
            self.privacy_display.show_anyway();
            self.redraw = true;
        }
    }
}
