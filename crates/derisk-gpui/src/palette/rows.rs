//! What the palette found.

use derisk_motion::{ease, f};
use gpui::{
    AnyElement, ClickEvent, Context, Div, InteractiveElement as _, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement as _, Styled, div, prelude::FluentBuilder as _, px,
};

use super::{Did, PaletteView, Press, Row};
use crate::{
    bar::{Bar, look::Look},
    icon::Icon,
};

impl PaletteView {
    /// How high a row is.
    const ROW: f32 = 40.0;
    /// How high the name of a group is.
    const HEADING: f32 = 18.0;
    /// Between two rows.
    const GAP: f32 = 3.0;
    /// How high the list grows before it scrolls.
    pub(super) const LIST: f32 = 9.0 * Self::ROW + 40.0;

    /// Which child of the list row `index` is.
    pub(super) fn child(rows: &[Row], index: usize) -> usize {
        let headed = (0..=index.min(rows.len().saturating_sub(1)))
            .filter(|&row| Self::heads(rows, row))
            .count();
        index + headed
    }

    /// Whether row `index` starts a group.
    fn heads(rows: &[Row], index: usize) -> bool {
        let heading = rows.get(index).map(|row| row.heading);
        index == 0 || heading != rows.get(index - 1).map(|row| row.heading)
    }

    pub(super) fn rows(
        &mut self,
        rows: &[Row],
        selected: usize,
        width: f32,
        look: &Look,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if rows.is_empty() {
            return div()
                .text_color(look.dim())
                .child("Type to search, or ask in plain words.")
                .into_any_element();
        }
        let mut list = div()
            .id("rows")
            .w_full()
            .max_h(px(Self::LIST))
            .overflow_y_scroll()
            .track_scroll(&self.list)
            .flex()
            .flex_col()
            .gap(px(Self::GAP));
        let mut top = 0.0;
        // A category can head two runs of rows (best matches first, then the
        // rest); each run's heading moves on its own.
        let mut headed: Vec<&str> = Vec::new();
        for (index, row) in rows.iter().enumerate() {
            if Self::heads(rows, index) {
                headed.push(row.heading);
                let nth = headed.iter().filter(|h| **h == row.heading).count();
                list = list.child(self.heading(row, nth, top, look));
                top += Self::HEADING + Self::GAP;
            }
            list = list.child(self.row(row, index == selected, top, width, look, cx));
            top += Self::ROW + Self::GAP;
        }
        list.into_any_element()
    }

    fn heading(&mut self, row: &Row, nth: usize, top: f32, look: &Look) -> Div {
        let key = format!("heading {} {nth}", row.heading);
        let shift = self.motion.glide(&key, top, f(18), ease::OUT);
        let key = format!("heading over {}", row.key);
        let shown = self.motion.appear(&key, 0.0, f(10), ease::SMOOTH);
        div()
            .relative()
            .top(px(shift))
            .flex_none()
            .h(px(Self::HEADING))
            .flex()
            .items_center()
            .text_size(px(11.0))
            .text_color(look.dim())
            .opacity(shown)
            .child(row.heading)
    }

    /// One row: icon, title, detail and shortcut. It fades in when it first
    /// shows and glides when rows above it come or go.
    fn row(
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
        let keys_width = keys.map_or(0.0, |keys| keys.len() as f32 * 7.0 + 16.0);
        let title = Bar::elide(&row.title, (width - 56.0 - keys_width) * 0.6, 15.0);
        let key = row.key.clone();
        let accent = look.accent;
        let side = match row.icon {
            Icon::Action(_) => 16.0,
            _ => 20.0,
        };
        div()
            .id(SharedString::from(row.key.clone()))
            .relative()
            .top(px(shift))
            .flex_none()
            .h(px(Self::ROW))
            .w_full()
            .pr(px(10.0))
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
                    .mr(px(4.0))
                    .flex()
                    .justify_center()
                    .child(row.icon.draw(side, &self.glyphs, look)),
            )
            .child(
                div()
                    .flex_none()
                    .whitespace_nowrap()
                    .text_size(px(15.0))
                    .child(title),
            )
            .child(
                div()
                    .ml(px(12.0))
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(13.0))
                    .text_color(look.dim())
                    .child(row.detail.clone()),
            )
            .children(keys.map(|keys| {
                div()
                    .flex_none()
                    .pl(px(16.0))
                    .font_family(crate::frame::Frame::monospace(cx).0)
                    .text_size(px(12.0))
                    .text_color(look.dim())
                    .child(keys.clone())
            }))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, _| {
                this.reply(Did::Pressed(Press::Row(key.clone())));
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::{PaletteView, Row};
    use crate::icon::Icon;

    #[test]
    fn the_list_counts_the_names_of_its_groups() {
        let row = |heading| Row {
            key: String::new(),
            heading,
            icon: Icon::Action(String::new()),
            title: String::new(),
            detail: String::new(),
            shortcut: None,
        };
        let rows = [row("Apps"), row("Apps"), row("Windows"), row("Apps")];
        let children = [0, 1, 2, 3].map(|index| PaletteView::child(&rows, index));
        assert_eq!(children, [1, 2, 4, 6]);
        assert_eq!(PaletteView::child(&[], 0), 1);
    }
}
