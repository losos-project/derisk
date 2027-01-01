//! The parts of the cards.

use derisk_motion::{ease, f};
use derisk_words::t;
use gpui::{
    AnyElement, ClickEvent, Context, Div, Hsla, InteractiveElement as _, IntoElement,
    ParentElement, Role, Stateful, StatefulInteractiveElement as _, Styled, div,
    prelude::FluentBuilder as _, px, relative, rgb,
};
use mcsapi_components_gpui::{Measure, Tokens};

use super::{Card, Did, Inline, Part, Text, Tone, WidgetsView};
use crate::bar::look::Look;
use derisk_gpui_kit::say::{Named, Reads};

impl WidgetsView {
    /// The red of what went wrong.
    const WRONG: u32 = 0xef_4444;
    /// How high a line with something to press is at least.
    const LINE: f32 = 18.0;
    /// The size of a clock's text.
    const DISPLAY: f32 = 44.0;

    pub(super) fn part(
        &mut self,
        card: &Card,
        id: usize,
        part: &Part,
        look: &Look,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match part {
            Part::Text(text) => Self::text(id, text, look).into_any_element(),
            Part::Progress(value, label) => {
                Self::progress(id, *value, label.as_deref(), look, cx).into_any_element()
            }
            Part::Row(items) => {
                let row = self.items(items, look, cx);
                row.id(id).into_any_element()
            }
            Part::Flow(items) => {
                let flow = self
                    .items(items, look, cx)
                    .flex_wrap()
                    .gap_y(Measure::space(3.0));
                flow.id(id).into_any_element()
            }
            Part::Grid(columns, cells) => {
                let grid = self.grid(*columns, cells, card.risen, look);
                grid.id(id).into_any_element()
            }
            Part::Field { id, hint, lines } => {
                let key = format!("{} {id}", card.key);
                self.typed(&key, hint, *lines, look, cx).into_any_element()
            }
        }
    }

    fn tone(tone: Tone, look: &Look) -> Hsla {
        match tone {
            Tone::Normal => look.ink,
            Tone::Accent => look.accent,
            Tone::Danger => rgb(Self::WRONG).into(),
        }
    }

    fn text(id: usize, text: &Text, look: &Look) -> Stateful<Div> {
        div()
            .text_color(Self::tone(text.tone, look))
            .when(text.display, |line| {
                line.text_size(Measure::text(Self::DISPLAY))
            })
            .reads(id, text.text.clone())
    }

    fn progress(
        id: usize,
        value: f32,
        label: Option<&str>,
        look: &Look,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let bar = || div().h(px(Self::LINE)).rounded_full();
        let done = bar()
            .absolute()
            .w(relative(value.clamp(0.0, 1.0)))
            .min_w(px(Self::LINE))
            .bg(look.filled);
        let name = label.unwrap_or(t!("Progress")).to_owned();
        let label = label.map(|label| {
            let text = div().absolute().left(px(8.0)).top_0().h_full().flex();
            text.items_center()
                .text_color(look.ink)
                .child(label.to_owned())
        });
        bar()
            .id(id)
            .named(Role::ProgressIndicator, name)
            .aria_numeric_value(f64::from(value.clamp(0.0, 1.0)))
            .aria_max_numeric_value(1.0)
            .relative()
            .w_full()
            .bg(Tokens::get(cx).background)
            .child(done)
            .children(label)
    }

    /// Text, icons, buttons and apps side by side. An icon takes the color
    /// and size of the row's first text.
    fn items(&self, items: &[Inline], look: &Look, cx: &mut Context<Self>) -> Div {
        let first = items.iter().find_map(|item| match item {
            Inline::Text(text) => Some(text),
            _ => None,
        });
        let color = first.map_or(look.ink, |text| Self::tone(text.tone, look));
        let large = first.is_some_and(|text| text.strong || text.display);
        let icon = if large { 16.0 } else { 14.0 };
        // Buttons beside text are the small kind, as in a list of failed
        // services; a row of buttons alone gets full-size ones.
        let height = if first.is_some() { 16.0 } else { Self::LINE };
        let items = items.iter().enumerate().map(|(id, item)| match item {
            Inline::Text(text) => Self::text(id, text, look).into_any_element(),
            Inline::Icon(name) => self.glyphs.show(name, icon, color),
            Inline::Button(label, press) => Self::button(id, label, press, look, cx)
                .h(px(height))
                .child(label.clone())
                .into_any_element(),
            Inline::App(icon, name, press) => {
                let icon = icon.draw(18.0, &self.glyphs, look);
                let button = Self::button(id, name, press, look, cx);
                let button = button.h(px(20.0)).gap(Measure::space(6.0));
                let name = div().min_w_0().truncate().child(name.clone());
                button.child(icon).child(name).into_any_element()
            }
        });
        div()
            .flex()
            .items_center()
            .min_h(px(Self::LINE))
            .gap_x(Measure::space(8.0))
            .children(items.collect::<Vec<_>>())
    }

    fn button(
        id: usize,
        name: &str,
        press: &[String],
        look: &Look,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (hover, press) = (look.hover, press.to_vec());
        div()
            .id(id)
            .named(Role::Button, name.to_owned())
            .max_w_full()
            .px(Measure::space(4.0))
            .flex()
            .items_center()
            .rounded(px(2.0))
            .bg(look.menu)
            .text_color(look.ink)
            .hover(move |button| button.bg(hover))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, _| {
                this.reply(Did::Pressed(press.clone()));
            }))
    }

    /// Cells share the card's width, and the current one (today, in the
    /// calendar) sits on an accent wash that comes in after the card.
    fn grid(&mut self, columns: usize, cells: &[Text], risen: f32, look: &Look) -> Div {
        let key = format!("wash {}", self.opening);
        let wash = 0.2 * self.motion.appear(&key, risen, f(8), ease::OUT);
        let columns = columns.max(1);
        let gap = Measure::space(4.0);
        let rows = cells.chunks(columns).enumerate().map(|(line, row)| {
            let missing = (row.len()..columns).map(|_| div().flex_1());
            let cells = row.iter().enumerate().map(|(column, cell)| {
                let current = cell.tone == Tone::Accent && !cell.text.is_empty();
                Self::text(line * columns + column, cell, look)
                    .aria_selected(current)
                    .flex_1()
                    .h(px(Self::LINE))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.0))
                    .when(current, |cell| cell.bg(look.accent.opacity(wash)))
            });
            div().flex().gap(gap).children(cells).children(missing)
        });
        div().flex().flex_col().gap(gap).children(rows)
    }
}
