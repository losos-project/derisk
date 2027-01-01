//! One thing the palette found.

use derisk_motion::{ease, f};
use derisk_nearest::Nearest;
use derisk_words::t;
use gpui::{
    AnyElement, ClickEvent, Context, InteractiveElement as _, IntoElement, ParentElement, Role,
    SharedString, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::Measure;

use super::{Detail, Did, PaletteView, Place, Press, Row};
use crate::{
    bar::{Bar, look::Look},
    icon::Icon,
};
use derisk_gpui_kit::say::Named;

impl PaletteView {
    /// How far the rows of an open group are set in.
    const fn inset() -> f32 {
        24.0
    }

    /// The arrow of a row that stands for more: it points at them, and turns
    /// when they come or go.
    fn arrow(&mut self, row: &Row, look: &Look) -> Option<AnyElement> {
        let open = row.place.is_open()?;
        let turn = if open { 0.25 } else { 0.0 };
        let key = format!("arrow of {}", row.key);
        let turn = turn + self.motion.glide(&key, turn, f(18), ease::OUT);
        Some(self.glyphs.arrow(turn, 14.0, look.ink))
    }

    /// One row: icon, title, detail and shortcut. It fades in when it first
    /// shows and glides when rows above it come or go.
    pub(super) fn row(
        &mut self,
        row: &Row,
        selected: bool,
        top: f32,
        width: f32,
        look: &Look,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let shown = self.motion.appear(&row.key, 0.0, f(10), ease::SMOOTH);
        let shift = self.motion.glide(&row.key, top, f(18), ease::OUT);
        let keys = row.shortcut.as_ref();
        let keys_width = keys.map_or(0.0, |keys| {
            let letters: f32 = keys.len().nearest();
            letters * 7.0 + 16.0
        });
        let inset = match row.place {
            Place::Within => Self::inset(),
            _ => 0.0,
        };
        let title = Bar::elide(
            &row.title,
            (width - inset - 56.0 - keys_width) * 0.6,
            Measure::text(15.0).into(),
        );
        let key = row.key.clone();
        let accent = look.accent;
        let arrow = self.arrow(row, look);
        let side = match row.icon {
            Icon::Action(_) => 16.0,
            _ => 20.0,
        };
        let detail = SharedString::from(row.detail.text().to_owned());
        div()
            .id(SharedString::from(row.key.clone()))
            .named(Role::ListBoxOption, row.title.clone())
            .aria_selected(selected)
            .when_some(
                row.place.is_open(),
                StatefulInteractiveElement::aria_expanded,
            )
            .when(!detail.is_empty(), |line| {
                line.aria_description(detail.clone())
            })
            .when_some(keys, |line, keys| line.aria_keyshortcuts(keys.clone()))
            .relative()
            .top(px(shift))
            .flex_none()
            .h(px(Self::row_height()))
            .w_full()
            .pl(px(inset))
            .pr(Measure::space(10.0))
            .flex()
            .items_center()
            .overflow_hidden()
            .rounded(px(8.0))
            .opacity(shown)
            .when(selected, |row| row.bg(accent.opacity(0.22)))
            .when(!selected, |row| {
                row.hover(move |row| row.bg(accent.opacity(0.1)))
            })
            .child(
                div()
                    .flex_none()
                    .w(px(36.0))
                    .mr(Measure::space(4.0))
                    .flex()
                    .justify_center()
                    .child(row.icon.draw(side, &self.glyphs, look)),
            )
            .child(
                div()
                    .flex_none()
                    .whitespace_nowrap()
                    .text_size(Measure::text(15.0))
                    .child(title),
            )
            .child(
                div()
                    .ml(Measure::space(12.0))
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(Measure::text(13.0))
                    .when(matches!(row.detail, Detail::About(_)), |line| {
                        line.text_color(look.dim())
                    })
                    .child(detail),
            )
            .children(keys.map(|keys| {
                div()
                    .flex_none()
                    .pl(Measure::space(16.0))
                    .font_family(derisk_gpui_kit::frame::Frame::monospace(cx).0)
                    .text_size(Measure::text(12.0))
                    .child(keys.clone())
            }))
            .children(arrow)
            .children(row.dismisses().then(|| self.dismiss(row, look, cx)))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, _| {
                this.reply(Did::Pressed(Press::Row(key.clone())));
            }))
    }

    /// The × of a notification.
    fn dismiss(&self, row: &Row, look: &Look, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (key, accent) = (row.key.clone(), look.accent);
        div()
            .id("dismiss")
            .named(Role::Button, t!("Dismiss"))
            .flex_none()
            .size(px(26.0))
            .ml(Measure::space(8.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(6.0))
            .hover(move |button| button.bg(accent.opacity(0.22)))
            .child(self.glyphs.show("window-close", 12.0, look.ink))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.reply(Did::Pressed(Press::Dismiss(key.clone())));
            }))
    }
}
