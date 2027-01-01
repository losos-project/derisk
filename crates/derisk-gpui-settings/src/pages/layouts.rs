//! The layouts on the Keyboard & pointer page: those the keyboard types, and
//! a field that finds more.

use derisk_gpui_kit::frame::Frame;
use derisk_install::locale;
use derisk_setup::Layout;
use derisk_system_settings::keyboard::KeyboardUi;
use derisk_words::t;
use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    px,
};
use mcsapi_components_gpui::{Input, Measure};

use crate::{SettingsWindow, field::Field};

/// The layouts chosen, and all there are.
#[derive(Default)]
pub(crate) struct Layouts {
    chosen: KeyboardUi,
    /// Read when the page first shows.
    installed: Option<Vec<Layout>>,
}

impl Layouts {
    fn installed(&mut self) -> &[Layout] {
        self.installed.get_or_insert_with(Layout::installed)
    }

    /// What those chosen are called, in their order.
    fn names(&mut self) -> Vec<String> {
        let groups = self.chosen.groups();
        let installed = self.installed();
        let called = |group| installed.iter().find(|layout| layout.group() == group);
        groups
            .into_iter()
            .map(|group| {
                let code = format!("{} {}", group.0, group.1);
                called(group).map_or(code, |layout| layout.description.clone())
            })
            .collect()
    }

    /// The first six to add that `text` finds, those it begins on top.
    fn found(&mut self, text: &str) -> Vec<Layout> {
        if text.trim().is_empty() {
            return Vec::new();
        }
        self.installed();
        let installed = self.installed.iter().flatten();
        let mut found: Vec<Layout> = installed
            .filter(|layout| locale::matches(&layout.description, text))
            .filter(|layout| self.chosen.takes(&layout.group()))
            .cloned()
            .collect();
        let text = text.trim().to_lowercase();
        found.sort_by_key(|layout| !layout.description.to_lowercase().starts_with(&text));
        found.truncate(6);
        found
    }
}

impl SettingsWindow {
    /// `parts` one under the other, filling the control column.
    fn stack(parts: Vec<AnyElement>) -> Div {
        div()
            .w_full()
            .flex()
            .flex_col()
            .items_start()
            .gap(Measure::space(6.0))
            .children(parts)
    }

    /// The rows about them.
    pub(super) fn layout_rows(&mut self, cx: &mut Context<Self>) -> Vec<Div> {
        self.layouts.chosen.poll();
        let names = self.layouts.names();
        let several = names.len() > 1;
        let free = !self.layouts.chosen.saving();
        let mut parts: Vec<AnyElement> = Vec::new();
        for (i, name) in names.into_iter().enumerate() {
            parts.push(if several && free {
                Self::removable(cx, ("layout", i), name, move |this| {
                    this.layouts.chosen.remove(i);
                })
            } else {
                // In line with the text of the ones that open.
                let side = Measure::space(if several { 8.0 } else { 0.0 });
                let line = div().px(side).py(Measure::space(6.0));
                line.child(name).into_any_element()
            });
        }
        if free {
            self.idle();
            let error = self.layouts.chosen.error().map(str::to_owned);
            parts.extend(error.map(|error| Self::failure(cx, error).into_any_element()));
            if self.layouts.chosen.has_room() {
                parts.extend(self.layout_adder(cx));
            }
        } else {
            parts.push(self.working(t!("Saving…"), cx).into_any_element());
        }
        let mut rows = vec![self.row(t!("Layouts"), Self::stack(parts))];
        if self.layouts.chosen.caps_switches() {
            let key = div().pt(Measure::space(6.0)).child(t!("Caps Lock"));
            rows.push(self.row(t!("Switch with"), key));
        }
        rows
    }

    /// The field, and what is typed in it finds.
    fn layout_adder(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let width = self.room.fit(if self.phone { 220.0 } else { 300.0 });
        let input = self.field(Field::NewLayout, cx);
        let typed = self.typed(Field::NewLayout, cx);
        let found = self.layouts.found(&typed).into_iter().map(|layout| {
            let group = layout.group();
            Frame::list_row(cx, format!("add-{}", layout.code()), false)
                .w(px(width))
                .child(layout.description)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.layouts.chosen.add(group.clone());
                    this.type_into(Field::NewLayout, String::new(), cx);
                    cx.notify();
                }))
                .into_any_element()
        });
        let found: Vec<AnyElement> = found.collect();
        let field = Input::new(&input).width(width).into_any_element();
        std::iter::once(field).chain(found).collect()
    }
}
