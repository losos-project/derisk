//! The Wallpaper page's pictures from Wallhaven.

use derisk_settings_model::Wallpaper;
use derisk_wallhaven::{Order, Picture};
use derisk_words::t;
use gpui::{
    AnyElement, Context, Div, InteractiveElement as _, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement as _, Styled, StyledImage as _, div, img,
    prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, Measure, Select, Spinner, Tokens};

use crate::{SettingsWindow, field::Field, thumbs::Thumb};
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    /// The page of the picture chosen, the search, and what it found.
    pub(super) fn online_rows(&mut self, chosen: &Wallpaper, cx: &mut Context<Self>) -> Vec<Div> {
        let mut rows = Vec::new();
        if let Some(page) = Picture::page(&chosen.path) {
            // It says who made the picture.
            let open = Button::new(t!("Show on Wallhaven"))
                .variant(ButtonVariant::Outline)
                .on_click(move |_, _, cx| cx.open_url(&page));
            let name = chosen.path.file_stem().unwrap_or_default();
            let picture = name.to_string_lossy().into_owned();
            let source = Frame::actions("wallhaven-page", picture, [open]);
            rows.push(self.row(t!("Source"), source));
        }
        rows.push(self.search_row(cx));
        if let Some(failed) = self.wallhaven.failed().map(str::to_owned) {
            rows.push(self.row("", Self::failure(cx, failed)));
        }
        if self.wallhaven.is_empty() {
            rows.push(self.row("", t!("Nothing was found.")));
        }
        let pictures = self.wallhaven.found().pictures().to_vec();
        if !pictures.is_empty() {
            let tiles: Vec<_> = pictures
                .into_iter()
                .map(|picture| self.online_tile(chosen, picture, cx))
                .collect();
            rows.push(
                self.row(
                    "",
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(Measure::space(8.0))
                        .children(tiles),
                ),
            );
        }
        if self.wallhaven.searching() {
            rows.push(self.row("", Spinner::new()));
        } else if self.wallhaven.found().more() {
            let more = Button::new(t!("More"))
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(|this, _, window, cx| this.more_wallhaven(window, cx)));
            rows.push(self.row("", more));
        }
        rows
    }

    fn search_row(&mut self, cx: &mut Context<Self>) -> Div {
        // What is beside the field, with the gaps between them.
        let (searching, ordering) = (90.0, 120.0);
        let input = self.field(Field::Wallhaven, cx);
        let chosen = Order::all()
            .iter()
            .position(|order| *order == self.wallhaven.order());
        let orders = Order::all().map(|order| order.label().to_owned());
        let order = Select::new("wallhaven-order", orders, chosen).on_change(cx.listener(
            |this, pick: &Option<usize>, window, cx| {
                if let Some(order) = pick.and_then(|index| Order::all().get(index).copied()) {
                    this.wallhaven.sort(order);
                    this.search_wallhaven(window, cx);
                }
            },
        ));
        let order = order.width(ordering);
        let search = Button::new(t!("Search"))
            .id("wallhaven-search")
            .on_click(cx.listener(|this, _, window, cx| this.search_wallhaven(window, cx)));
        // On a line of its own where all three do not fit on one.
        let beside = if self.phone {
            searching
        } else {
            searching + ordering + 8.0
        };
        let field = Input::new(&input).width((self.room.control - beside).clamp(134.0, 320.0));
        let line = div()
            .id("wallhaven-line")
            .anchor_scroll(Some(self.wallhaven.top().clone()))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Measure::space(8.0))
            .child(field)
            .child(search)
            .child(order);
        self.row(t!("Wallhaven"), line)
    }

    /// A picture that was found, with its size under it, ringed while it is
    /// the one chosen. A click downloads it.
    fn online_tile(
        &self,
        wallpaper: &Wallpaper,
        picture: Picture,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = Tokens::get(cx);
        let chosen = wallpaper
            .path
            .file_name()
            .is_some_and(|name| *name == *picture.file_name());
        let keeping = self.wallhaven.keeps(&picture);
        let [width, height] = picture.size();
        let shown = match self.wallhaven.preview(&picture) {
            Thumb::Ready(preview) => img(preview)
                .size_full()
                .object_fit(ObjectFit::Cover)
                .into_any_element(),
            Thumb::Failed => t!("No preview").into_any_element(),
            Thumb::Loading => div().into_any_element(),
        };
        let screen = div()
            .relative()
            .w(px(156.0))
            .h(Measure::control(98.0))
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded(px(6.0))
            .border_1()
            .border_color(t.border)
            .bg(t.field)
            .text_size(Measure::text(12.0))
            .child(shown)
            .when(keeping, |screen| {
                let busy = div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center();
                screen.child(busy.bg(gpui::black().opacity(0.5)).child(Spinner::new()))
            })
            .when(chosen, |screen| screen.border_2().border_color(t.primary));
        div()
            .id(format!("wallhaven-{}", picture.id()))
            .w(px(156.0))
            .flex()
            .flex_col()
            .gap(Measure::space(4.0))
            .cursor_pointer()
            .child(screen)
            .child(
                div()
                    .text_size(Measure::text(11.0))
                    .child(format!("{width} × {height}")),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.keep_wallhaven(picture.clone(), cx);
            }))
            .into_any_element()
    }
}
