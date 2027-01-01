//! What the palette found.

use derisk_motion::{ease, f};
use derisk_words::t;
use gpui::{
    AnyElement, ClickEvent, Context, Div, InteractiveElement as _, IntoElement, ParentElement,
    Role, StatefulInteractiveElement as _, Styled, div, px,
};
use mcsapi_components_gpui::ScrollArea;

use super::{Did, Kind, PaletteView, Press, Row};
use crate::bar::look::Look;
use derisk_gpui_kit::say::{Named, Reads};

impl PaletteView {
    /// How high a row is.
    pub(super) const ROW: f32 = 40.0;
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
                .flex_none()
                .text_color(look.dim())
                .reads("hint", t!("Type to search, or ask in plain words."))
                .into_any_element();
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
            top += Self::ROW + Self::GAP;
        }
        Self::at_most(Self::LIST, list).into_any_element()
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
            .text_size(px(11.0))
            .text_color(look.dim())
            .opacity(shown)
            .child(div().flex_1().child(row.heading))
            .children((row.kind == Kind::Notification).then(|| Self::dismiss_all(look, cx)))
    }

    /// The button over the notifications that removes them.
    fn dismiss_all(look: &Look, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let ink = look.ink;
        div()
            .id("dismiss all")
            .named(Role::Button, t!("Dismiss all notifications"))
            .flex_none()
            .px(px(14.0))
            .hover(move |button| button.text_color(ink))
            .child(t!("Dismiss all"))
            .on_click(cx.listener(|this, _: &ClickEvent, _, _| {
                this.reply(Did::Pressed(Press::DismissAll));
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, PaletteView, Row};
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
            kind: Kind::One,
        };
        let rows = [row("Apps"), row("Apps"), row("Windows"), row("Apps")];
        let children = [0, 1, 2, 3].map(|index| PaletteView::child(&rows, index));
        assert_eq!(children, [1, 2, 4, 6]);
        assert_eq!(PaletteView::child(&[], 0), 1);
    }
}
