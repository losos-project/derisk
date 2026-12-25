//! The picker's window: what it holds, and how it opens and answers.

use std::{cell::Cell, rc::Rc};

use gpui::{
    App, AppContext, Bounds, FocusHandle, Pixels, Point, Window, WindowBounds, WindowKind,
    WindowOptions, point, px,
};

use super::{Answer, Pick, to_image};
use derisk_gpui_kit::ThemeWatch;

/// The fullscreen window over the frozen screenshot.
pub(super) struct Picker {
    pub(super) pick: Pick,
    /// The screenshot's pixels, for the color under the pointer.
    pixels: Option<image::RgbaImage>,
    pub(super) size: (u32, u32),
    pub(super) focus: FocusHandle,
    pub(super) pointer: Option<Point<Pixels>>,
    pub(super) pressed: Option<Point<Pixels>>,
    answer: Rc<Cell<Option<Answer>>>,
}

fn xy(p: Point<Pixels>) -> (f32, f32) {
    (f32::from(p.x), f32::from(p.y))
}

impl Picker {
    pub(super) fn pixel(&self, at: Point<Pixels>, window: &Window) -> (u32, u32) {
        let view = window.viewport_size();
        to_image(
            xy(at),
            (f32::from(view.width), f32::from(view.height)),
            self.size,
        )
    }

    pub(super) fn color(&self, at: Point<Pixels>, window: &Window) -> Option<[u8; 3]> {
        let (x, y) = self.pixel(at, window);
        let p = self.pixels.as_ref()?.get_pixel_checked(x, y)?;
        Some([p[0], p[1], p[2]])
    }

    pub(super) fn finish(&self, answer: Option<Answer>, window: &mut Window) {
        self.answer.set(answer);
        window.remove_window();
    }
}

/// Shows the picker until the person picks or cancels.
pub fn pick(pick: Pick) -> Option<Answer> {
    let pixels = image::open(&pick.image).ok().map(|i| i.to_rgba8());
    let size = pixels
        .as_ref()
        .map_or((0, 0), image::ImageBuffer::dimensions);
    if size.0 == 0 || size.1 == 0 {
        tracing::error!("cannot read the screenshot {}", pick.image.display());
        return None;
    }
    let answer = Rc::new(Cell::new(None));
    let result = answer.clone();
    gpui_platform::application()
        .with_assets(mcsapi_components_gpui::Assets::new())
        .run(move |cx: &mut App| {
            derisk_gpui_kit::theme::install(ThemeWatch::default().poll().unwrap_or_default(), cx);
            let display = cx.primary_display();
            let bounds = display.map_or_else(
                || Bounds::new(point(px(0.0), px(0.0)), gpui::size(px(1280.0), px(800.0))),
                |d| d.bounds(),
            );
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Fullscreen(bounds)),
                titlebar: None,
                kind: WindowKind::Normal,
                app_id: Some("org.derisk.picker".into()),
                ..Default::default()
            };
            let opened = cx.open_window(options, |window, cx| {
                cx.new(|cx| {
                    let focus = cx.focus_handle();
                    window.focus(&focus, cx);
                    Picker {
                        pick,
                        pixels,
                        size,
                        focus,
                        pointer: None,
                        pressed: None,
                        answer: result,
                    }
                })
            });
            if let Err(error) = opened {
                tracing::error!("opening the picker: {error}");
                cx.quit();
                return;
            }
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            cx.activate(true);
        });
    answer.get()
}
