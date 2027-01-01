//! What a picker asks under the listing: the name to save under, the kind of
//! files to list, and whatever else the app wants to know.

use derisk_file_choice::{Choice, What};
use derisk_words::t;
use gpui::{Context, Div, IntoElement, ParentElement as _, Styled as _, div};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, Measure, Select, Switch};

use super::Files;

impl Files {
    /// The name's field, and the row with Cancel and the button that picks.
    pub(super) fn picker_bar(&self, cx: &mut Context<Self>) -> Option<Div> {
        let (picker, picking) = (self.picker.as_ref()?, self.app.picking.as_ref()?);
        let is_saving = picking.what() == What::Save;
        let name = is_saving.then(|| Input::new(&picker.name));
        let choices = picking.choices().iter().enumerate();
        let choices = choices.map(|(index, choice)| Self::choice(index, choice, cx));
        let choices: Vec<_> = choices.collect();
        let cancel = Button::new(t!("Cancel"))
            .variant(ButtonVariant::Outline)
            .on_click(cx.listener(|this, _, _, cx| this.close(cx)));
        let pick = Button::new(picking.verb().to_owned())
            .id("pick")
            .enabled(self.app.can_accept())
            .on_click(cx.listener(|this, _, _, cx| this.accept(cx)));
        let asked = Self::row()
            .flex_1()
            .flex_wrap()
            .children(self.filters(cx))
            .children(choices)
            .children(self.read_only(cx));
        let bar = div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(Measure::space(12.0));
        Some(
            bar.children(name).child(
                Self::row()
                    .items_end()
                    .child(asked)
                    .child(cancel)
                    .child(pick),
            ),
        )
    }

    fn row() -> Div {
        div().flex().items_center().gap(Measure::space(12.0))
    }

    /// The kinds of files to choose between, if there are several.
    fn filters(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let (filters, chosen) = self.app.picking.as_ref()?.filters();
        if filters.len() < 2 {
            return None;
        }
        let names = filters.iter().map(|filter| filter.name.clone());
        let choose = cx.listener(|this, chosen: &Option<usize>, window, cx| {
            if let Some(chosen) = *chosen {
                this.app.choose_filter(chosen);
            }
            window.focus(&this.focus, cx);
            this.sync(cx);
        });
        let select = Select::new("filter", names, Some(chosen)).label(t!("Kind of files"));
        Some(select.width(220.0).on_change(choose))
    }

    /// Whether the app gets what is opened only to read it.
    fn read_only(&self, cx: &mut Context<Self>) -> Option<Switch> {
        let picking = self.app.picking.as_ref()?;
        if !matches!(picking.what(), What::File | What::Files) {
            return None;
        }
        let set = cx.listener(|this, read_only: &bool, _, cx| {
            if let Some(picking) = &mut this.app.picking {
                picking.read_only = *read_only;
            }
            cx.notify();
        });
        let switch = Switch::new("read-only", picking.read_only).label(t!("Open read-only"));
        Some(switch.on_change(set))
    }

    /// One thing the app asks: an option to choose, or a switch.
    fn choice(index: usize, choice: &Choice, cx: &mut Context<Self>) -> Div {
        if choice.options.is_empty() {
            let set = cx.listener(move |this, on: &bool, _, cx| {
                this.choose(index, if *on { "true" } else { "false" }, cx);
            });
            let switch = Switch::new(("choice", index), choice.chosen == "true");
            return Self::row().child(switch.label(choice.label.clone()).on_change(set));
        }
        let mut ids = choice.options.iter().map(|(id, _)| id.clone());
        let chosen = ids.clone().position(|id| id == choice.chosen);
        let ids: Vec<_> = ids.by_ref().collect();
        let set = cx.listener(move |this, chosen: &Option<usize>, window, cx| {
            if let Some(id) = chosen.and_then(|chosen| ids.get(chosen)) {
                this.choose(index, id, cx);
            }
            window.focus(&this.focus, cx);
        });
        let names = choice.options.iter().map(|(_, name)| name.clone());
        let select = Select::new(("choice", index), names, chosen).label(choice.label.clone());
        Self::row()
            .child(choice.label.clone())
            .child(select.on_change(set))
    }

    fn choose(&mut self, index: usize, chosen: &str, cx: &mut Context<Self>) {
        if let Some(picking) = &mut self.app.picking {
            picking.choose(index, chosen);
        }
        cx.notify();
    }
}
