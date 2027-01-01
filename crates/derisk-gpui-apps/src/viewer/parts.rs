//! The pieces of the viewer's window: the header and the picture.

use derisk_viewer::{Step, Zoom};
use derisk_words::t;
use gpui::{
    AnyElement, Context, Div, InteractiveElement as _, IntoElement, MouseButton, ObjectFit,
    ParentElement, Role, Styled, StyledImage as _, Window, div, img, px,
};
use mcsapi_components_gpui::{Button, ButtonVariant, ScrollArea};

use super::{Shown, Viewer, picture::Picture};
use derisk_gpui_kit::{frame::Frame, say::Named as _};

impl Viewer {
    /// The open picture's icon and name, its folder, size and place, and the ways to
    /// the others.
    pub(super) fn header(&self, phone: bool, cx: &mut Context<Self>) -> Div {
        let Some(gallery) = self.gallery() else {
            return Frame::header(cx, phone, t!("Image Viewer"), "", Vec::new());
        };
        let path = gallery.current();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let folder = path.parent().map(|folder| folder.display().to_string());
        let ways = [(t!("Previous"), Step::Previous), (t!("Next"), Step::Next)];
        let ways = ways.map(|(label, step)| {
            Button::new(label)
                .variant(ButtonVariant::Outline)
                .enabled(gallery.can(step))
                .on_click(cx.listener(move |this, _, window, cx| this.turn(step, window, cx)))
                .into_any_element()
        });
        let [size, zoom, place] = self.facts();
        let facts = Frame::facts([folder.unwrap_or_default(), size, zoom, place]);
        let title = Frame::file_title(cx, &self.glyphs, &name);
        Frame::header(cx, phone, title, facts, ways.into())
    }

    /// The picture, or why there is none.
    pub(super) fn stage(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let stage = div().flex_1().min_h_0().flex().flex_col();
        let empty = match (&self.gallery, &self.shown) {
            (Err(error), _) => (t!("Cannot open this"), error.to_string()),
            (Ok(None), _) => (
                t!("No pictures here"),
                t!("Press Print to take a screenshot, or open a picture from Files.").to_owned(),
            ),
            (Ok(Some(_)), Shown::Failed(error)) => (t!("Cannot show this picture"), error.clone()),
            (Ok(Some(_)), Shown::Loading) => (t!("Opening…"), String::new()),
            (Ok(Some(_)), Shown::Picture(picture)) => {
                return stage.child(self.picture(picture, window, cx));
            }
        };
        stage.child(Frame::empty(cx, empty.0, empty.1))
    }

    /// The picture, which scrolls and drags once it is larger than the window.
    fn picture(&self, picture: &Picture, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let name = self.gallery().map(|gallery| gallery.current().file_name());
        let name = name.flatten().unwrap_or_default().to_string_lossy();
        let [width, height] = picture.size.map(|side| side / window.scale_factor());
        // An ID keeps a moving picture's place between frames.
        let shown = img(picture.image.clone())
            .id("picture")
            .named(Role::Image, name.into_owned())
            .flex_none();
        let middle = div().flex_none().flex().items_center().justify_center();
        let content = match self.zoom {
            // The layout fits it, so it follows a window that is resized.
            Zoom::Fit => middle.size_full().child(
                shown
                    .size_full()
                    .max_w(px(width))
                    .max_h(px(height))
                    .object_fit(ObjectFit::Contain),
            ),
            Zoom::Scale(scale) => {
                let (width, height) = (px(width * scale), px(height * scale));
                middle
                    .min_w_full()
                    .min_h_full()
                    .w(width)
                    .h(height)
                    .child(shown.w(width).h(height).object_fit(ObjectFit::Fill))
            }
        };
        ScrollArea::both("stage")
            .track(&self.scroll)
            .on_scroll_wheel(cx.listener(Self::wheel))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event, _, _| this.take_hold(event)),
            )
            .on_mouse_move(cx.listener(|this, event, window, cx| this.drag(event, window, cx)))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.grab = None),
            )
            .child(content)
            .into_any_element()
    }

    /// The picture's size and place, and the zoom.
    fn facts(&self) -> [String; 3] {
        let size = match &self.shown {
            Shown::Picture(picture) => {
                let [width, height] = picture.size;
                format!("{width:.0} × {height:.0}")
            }
            _ => String::new(),
        };
        let zoom = match self.zoom {
            Zoom::Scale(scale) => Zoom::percent(scale),
            Zoom::Fit => String::new(),
        };
        let place = self.gallery().map(derisk_viewer::Gallery::place);
        let place = place.map(|(at, of)| t!("%{at} of %{of}", at, of));
        [size, zoom, place.unwrap_or_default()]
    }
}
