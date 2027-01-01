//! The Graphics card page: a switch for every app.

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Input, Measure, Switch};

use crate::{SettingsWindow, field::Field};

impl SettingsWindow {
    pub(super) fn graphics(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let filter = self.field(Field::Filter, cx);
        let needle = self.typed(Field::Filter, cx).to_lowercase();
        let mut apps = self.app.graphics_apps().to_vec();
        apps.retain(|app| {
            app.name.to_lowercase().contains(&needle) || app.id.to_lowercase().contains(&needle)
        });
        let switches = apps.into_iter().map(|app| {
            let on = self.app.draws_with_card(&app.id);
            let id = format!("card-{}", app.id);
            let change = cx.listener(move |this, on: &bool, _, cx| {
                this.app.draw_with_card(&app.id, *on);
                cx.notify();
            });
            Self::line(Switch::new(id, on).label(app.name).on_change(change))
        });
        div()
            .flex()
            .flex_col()
            .gap(Measure::space(10.0))
            .child(Input::new(&filter).width(200.0))
            .children(switches.collect::<Vec<_>>())
            .into_any_element()
    }
}
