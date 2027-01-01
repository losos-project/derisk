//! The tiles pages are made of: an app, a category, and the grid of apps.

use derisk_words::t;
use std::ops::Range;

use derisk_store::{App, Category, Page, Trial};
use gpui::{
    AnyElement, Context, Div, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement, SharedString, Stateful, StatefulInteractiveElement as _, Styled,
    UniformListScrollHandle, Window, div, px, uniform_list,
};
use mcsapi_components_gpui::{ScrollBar, Tokens};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    /// The least width of an app's tile.
    const TILE_WIDTH: f32 = 280.0;
    /// The height of an app's tile.
    const TILE_HEIGHT: f32 = 76.0;

    /// An entry that opens `page` when clicked, and takes the hover colour.
    /// A right click offers what can be done to an app.
    pub(super) fn tappable(cx: &mut Context<Self>, id: SharedString, page: Page) -> Stateful<Div> {
        let (hover, radius) = (Tokens::get(cx).hover, Tokens::get(cx).radius);
        let app = match &page {
            Page::App(id) => Some(id.clone()),
            _ => None,
        };
        div()
            .flex_none()
            .rounded(radius)
            .id(id)
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, _, _| this.pointed.clone_from(&app)),
            )
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .on_click(cx.listener(move |this, _, _, cx| this.go(page.clone(), cx)))
    }

    /// An app's tile: icon, name, summary and what is true of it.
    pub(super) fn tile(
        &mut self,
        list: &str,
        app: &App,
        width: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut marks = Vec::new();
        if self.model.updates.iter().any(|id| id == app.id()) {
            marks.push(t!("Update ready"));
        } else if self.model.installed.contains_key(app.id()) {
            marks.push(t!("Installed"));
        }
        if app.component.verified {
            marks.push(t!("✔ Verified"));
        }
        let trial = self.model.apps().trial(app);
        marks.extend(trial.as_ref().and_then(Trial::mark));
        let from = self.from(app);
        marks.extend(from.as_deref());
        let icon = self.icon(app, 48.0, cx);
        let text = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(app.component.name.clone()),
            )
            .child(Frame::note(cx, app.component.summary.clone()).truncate())
            .children((!marks.is_empty()).then(|| Frame::note(cx, marks.join(" · ")).truncate()));
        Self::tappable(
            cx,
            Self::key(&["tile", list, app.id()]),
            Page::App(app.id().to_owned()),
        )
        .w(px(width))
        .h(px(Self::TILE_HEIGHT))
        .flex()
        .items_center()
        .gap(px(12.0))
        .px(px(12.0))
        .child(icon)
        .child(text)
        .into_any_element()
    }

    /// A category's tile: its icon, its name and how many apps it holds.
    pub(super) fn category_tile(
        &self,
        category: Category,
        count: usize,
        width: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ink = Tokens::get(cx).foreground;
        let icon = self.glyphs.show(category.icon(), 28.0, ink);
        Self::tappable(
            cx,
            Self::key(&["category", category.name()]),
            Page::Category(category, None),
        )
        .w(px(width))
        .h(px(56.0))
        .px(px(14.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(icon)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(category.name()),
                )
                .child(Frame::note(cx, Self::apps(count))),
        )
        .into_any_element()
    }

    /// Tiles for the apps `ids` in as many columns as fit, only the rows in
    /// view laid out, so a category of a thousand apps scrolls as smoothly
    /// as one of ten.
    pub(super) fn grid(
        list: SharedString,
        ids: Vec<String>,
        phone: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (columns, width) = Self::columns(window, phone, Self::TILE_WIDTH, u8::MAX);
        let rows = ids.len().div_ceil(columns);
        let name = list.clone();
        let scroll = window
            .use_keyed_state(list.clone(), cx, |_, _| UniformListScrollHandle::new())
            .read(cx)
            .clone();
        let bar = ScrollBar::new(list.clone(), &scroll).outside(Frame::BESIDE);
        let tiles = uniform_list(
            list,
            rows,
            cx.processor(move |this: &mut Self, range: Range<usize>, _, cx| {
                let apps = this.model.apps();
                range
                    .map(|row| {
                        let tiles: Vec<AnyElement> = ids
                            .iter()
                            .skip(row * columns)
                            .take(columns)
                            .filter_map(|id| apps.get(id))
                            .map(|app| this.tile(&name, app, width, cx))
                            .collect();
                        div()
                            .pb(px(Self::GAP))
                            .child(div().flex().gap(px(Self::GAP)).children(tiles))
                    })
                    .collect()
            }),
        )
        .track_scroll(&scroll)
        .flex_1();
        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .child(tiles)
            .child(bar)
            .into_any_element()
    }
}
