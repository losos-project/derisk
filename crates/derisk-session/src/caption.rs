//! What the agent says it is doing, beside its cursor.

use derisk_gpui_shell::caption::CaptionView;
use mcsapi_compositor::canvas::{Color32, Painter, Pos2, Rect, RectShape, Vec2};

use super::{
    Session,
    chrome_bar::input::{Placed, Pointer},
    overlay::Link,
};

/// The session's part of it.
#[derive(Default)]
pub(super) struct Layer {
    pub(super) link: Link<CaptionView>,
    /// What the window was last told to say.
    said: String,
}

impl Layer {
    /// From the cursor's tip to it.
    const AWAY: Vec2 = Vec2::new(16.0, 14.0);
    const RADIUS: f32 = 4.0;
    /// What is under it shows a little.
    const TINT: Color32 = Color32::from_white_alpha(230);
}

impl Session {
    /// Paints `words` beside the cursor, whose tip is `at`, once GPUI wrote
    /// them.
    pub(super) fn caption(&mut self, painter: &Painter, at: Pos2, words: &str) {
        let layer = &mut self.caption;
        if layer.said != words {
            words.clone_into(&mut layer.said);
            layer.link.show(Some(words.to_owned()));
        }
        let title = CaptionView::title(words);
        let picture = layer.link.picture();
        let Some(picture) = picture.filter(|p| p.title == title).cloned() else {
            return;
        };
        let rect = Rect::from_min_size((at + Layer::AWAY).round(), picture.size);
        let chip = RectShape::filled(rect, Layer::RADIUS, Layer::TINT);
        painter.rect(chip.with_texture(picture.texture, Rect::WHOLE));
        let placed = Placed {
            window: picture.window,
            rect,
            grab: false,
        };
        let scale = painter.canvas().scale();
        layer.link.point(scale, placed, &Pointer::default());
    }
}
