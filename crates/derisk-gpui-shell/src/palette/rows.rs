//! What the palette found.

use derisk_motion::{ease, f};
use derisk_words::t;
use gpui::{
    AnyElement, ClickEvent, Context, Div, InteractiveElement as _, IntoElement, ParentElement,
    Role, StatefulInteractiveElement as _, Styled, div, px,
};
use mcsapi_components_gpui::{Measure, ScrollArea};

use super::{Did, PaletteView, Place, Press, Row, signs::Sign};
use crate::bar::look::Look;
use derisk_gpui_kit::say::Named;

impl PaletteView {
    /// How high a row is.
    pub(super) fn row_height() -> f32 {
        Measure::control(40.0).into()
    }

    /// How high the name of a group is.
    const HEADING: f32 = 18.0;
    /// Between two rows.
    const GAP: f32 = 3.0;

    /// How high the list grows before it scrolls.
    fn list_height() -> f32 {
        9.0 * Self::row_height() + 40.0
    }

    /// Which child of the list row `index` is.
    pub(super) fn child(rows: &[Row], index: usize) -> usize {
        let headed = (0..=index.min(rows.len().saturating_sub(1)))
            .filter(|&row| Self::heads(rows, row))
            .count();
        index + headed
    }

    /// Whether row `index` starts a category. The rows under an open one
    /// belong to its category, whatever their own is.
    fn heads(rows: &[Row], index: usize) -> bool {
        let beside = |row: &&Row| row.place != Place::Within;
        let heading = |row: &Row| row.heading;
        let Some(row) = rows.get(index) else {
            return index == 0;
        };
        let above = rows[..index].iter().rfind(beside);
        beside(&row) && Some(row.heading) != above.map(heading)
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
            return div().into_any_element();
        }
        let mut list = ScrollArea::down("rows")
            .hug()
            .track(&self.list)
            .named(Role::ListBox, t!("Results"))
            .w_full()
            .gap(px(Self::GAP));
        let mut top = 0.0;
        // A category can head two runs of rows (best matches first, then the
        // rest); each run's heading moves on its own.
        let mut headed: Vec<&str> = Vec::new();
        for (index, row) in rows.iter().enumerate() {
            if Self::heads(rows, index) {
                headed.push(row.heading);
                let nth = headed.iter().filter(|h| **h == row.heading).count();
                list = list.child(self.heading(row, nth, top, look, cx));
                top += Self::HEADING + Self::GAP;
            }
            list = list.child(self.row(row, index == selected, top, width, look, cx));
            top += Self::row_height() + Self::GAP;
        }
        Self::at_most(Self::list_height(), list).into_any_element()
    }

    /// `list`, `height` high at most, and less when the card has less room.
    pub(super) fn at_most(height: f32, list: ScrollArea) -> Div {
        let room = div().min_h_0().max_h(px(height)).flex().flex_col();
        room.child(list)
    }

    fn heading(
        &mut self,
        row: &Row,
        nth: usize,
        top: f32,
        look: &Look,
        cx: &mut Context<Self>,
    ) -> Div {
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
            .gap(Measure::space(8.0))
            .text_size(Measure::text(11.0))
            .opacity(shown)
            .child(row.heading)
            .children(Sign::of(row.heading).map(String::from))
            .child(div().flex_1())
            .children(row.dismisses().then(|| Self::dismiss_all(look, cx)))
    }

    /// The button over the notifications that removes them.
    fn dismiss_all(look: &Look, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let over = look.accent.opacity(0.1);
        div()
            .id("dismiss all")
            .named(Role::Button, t!("Clear the notification centre"))
            .flex_none()
            .px(Measure::space(14.0))
            .rounded(px(8.0))
            .hover(move |button| button.bg(over))
            .child(t!("Clear"))
            .on_click(cx.listener(|this, _: &ClickEvent, _, _| {
                this.reply(Did::Pressed(Press::DismissAll));
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::{PaletteView, Place};
    use crate::icon::Icon;
    use crate::palette::{Detail, Row};

    #[test]
    fn the_list_counts_the_names_of_its_groups() {
        let row = |heading, place| Row {
            key: String::new(),
            heading,
            icon: Icon::Action(String::new()),
            title: String::new(),
            detail: Detail::State(String::new()),
            shortcut: None,
            place,
        };
        let rows = [
            row("Apps", Place::Alone),
            row("Apps", Place::Open),
            row("Menus", Place::Within),
            row("Apps", Place::Alone),
            row("Windows", Place::Alone),
            row("Apps", Place::Folded),
        ];
        let children = [0, 1, 2, 3, 4, 5].map(|index| PaletteView::child(&rows, index));
        assert_eq!(children, [1, 2, 3, 4, 6, 8]);
        assert_eq!(PaletteView::child(&[], 0), 1);
    }
}
