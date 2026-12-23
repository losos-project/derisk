//! The pieces of the viewer's window: the header, the picture and the action
//! bar.

use derisk_viewer::{Step, Zoom};
use gpui::{
    AnyElement, Context, Div, InteractiveElement as _, IntoElement, MouseButton, ObjectFit,
    ParentElement, Role, StatefulInteractiveElement as _, Styled, StyledImage as _, Window, div,
    img, px,
};
use mcsapi_components_gpui::{Button, ButtonVariant};

use super::{Shown, Viewer, picture::Picture};
use crate::{frame::Frame, say::Named as _};

impl Viewer {
    /// The open picture's name and folder, and the ways to the others.
    pub(super) fn header(&self, phone: bool, cx: &mut Context<Self>) -> Div {
        let Some(gallery) = self.gallery() else {
            return Frame::header(cx, phone, "Image Viewer", "", Vec::new());
        };
        let path = gallery.current();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let folder = path.parent().map(|folder| folder.display().to_string());
        let ways = [("Previous", Step::Previous), ("Next", Step::Next)];
        let ways = ways.map(|(label, step)| {
            Button::new(label)
                .variant(ButtonVariant::Outline)
                .enabled(gallery.can(step))
                .on_click(cx.listener(move |this, _, window, cx| this.turn(step, window, cx)))
                .into_any_element()
        });
        let (name, folder) = (name.into_owned(), folder.unwrap_or_default());
        Frame::header(cx, phone, name, folder, ways.into())
    }

    /// The card with the picture, or with why there is none.
    pub(super) fn stage(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let card = Frame::card(cx).flex_1().min_h_0().flex().flex_col();
        let empty = match (&self.gallery, &self.shown) {
            (Err(error), _) => ("Cannot open this", error.to_string()),
            (Ok(None), _) => (
                "No pictures here",
                "Press Print to take a screenshot, or open a picture from Files.".to_owned(),
            ),
            (Ok(Some(_)), Shown::Failed(error)) => ("Cannot show this picture", error.clone()),
            (Ok(Some(_)), Shown::Loading) => ("Opening…", String::new()),
            (Ok(Some(_)), Shown::Picture(picture)) => {
                return card.child(self.picture(picture, window, cx));
            }
        };
        card.child(Frame::empty(cx, empty.0, empty.1))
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
        div()
            .id("stage")
            .flex_1()
            .min_h_0()
            .flex()
            .overflow_scroll()
            .track_scroll(&self.scroll)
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
    pub(super) fn action_bar(&self, phone: bool, window: &Window, cx: &mut Context<Self>) -> Div {
        let mut status = Vec::new();
        if let Shown::Picture(picture) = &self.shown {
            let [width, height] = picture.size;
            status.push(format!("{width:.0} × {height:.0}"));
        }
        if let Zoom::Scale(scale) = self.zoom {
            status.push(Zoom::percent(scale));
        }
        if let Some((at, of)) = self.gallery().map(derisk_viewer::Gallery::place) {
            status.push(format!("{at} of {of}"));
        }
        let status = Frame::note(cx, status.join(" · ")).into_any_element();
        let scale = self.scale(window);
        let outline = |label: &'static str| {
            Button::new(label)
                .variant(ButtonVariant::Outline)
                .enabled(scale.is_some())
        };
        let fits = self.zoom == Zoom::Fit;
        let actual = self.zoom == Zoom::ACTUAL;
        let buttons = vec![
            outline("Zoom out")
                .on_click(cx.listener(|this, _, window, cx| this.closer(-1.0, window, cx)))
                .into_any_element(),
            outline("Zoom in")
                .on_click(cx.listener(|this, _, window, cx| this.closer(1.0, window, cx)))
                .into_any_element(),
            outline("Actual size")
                .enabled(scale.is_some() && !actual)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.zoom_to(Zoom::ACTUAL, window, cx);
                }))
                .into_any_element(),
            outline("Fit")
                .enabled(scale.is_some() && !fits)
                .on_click(cx.listener(|this, _, window, cx| this.zoom_to(Zoom::Fit, window, cx)))
                .into_any_element(),
        ];
        if phone {
            // A phone has no room for the line beside the buttons.
            let buttons = div().flex().flex_wrap().gap(px(8.0)).children(buttons);
            return div()
                .flex_none()
                .child(Frame::action_bar(cx, vec![status], Vec::new()))
                .child(buttons.px(px(12.0)).py(px(8.0)));
        }
        Frame::action_bar(cx, vec![status], buttons)
    }
}
