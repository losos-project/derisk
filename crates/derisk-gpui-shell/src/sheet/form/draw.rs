//! The fields and the choices of a question.

use derisk_dialogs::Choice;
use gpui::{Context, Div, ParentElement as _, Styled as _, div, img};
use mcsapi_components_gpui::{Input, Label, Measure, Select, Switch};

use super::{Form, SheetView};

impl Form {
    /// What went wrong the last time, if anything.
    pub(in super::super) fn trouble(&self) -> Option<&str> {
        self.question.trouble()
    }

    /// Everything there is to fill in, from the top to the bottom.
    pub(in super::super) fn parts(&self, cx: &mut Context<SheetView>) -> Vec<Div> {
        let mut parts: Vec<_> = self.fields().collect();
        // The picture is of what the first field names.
        if let Some(picture) = &self.picture {
            let size = Measure::control(48.0);
            let picture = img(picture.clone()).flex_none().size(size);
            let row = div().flex().items_end().gap(Measure::space(12.0));
            let first = (!parts.is_empty()).then(|| parts.remove(0).flex_1().min_w_0());
            parts.insert(0, row.child(picture).children(first));
        }
        let choices = self.question.asked().iter().enumerate();
        parts.extend(choices.map(|(index, choice)| self.choice(index, choice, cx)));
        parts
    }

    fn fields(&self) -> impl Iterator<Item = Div> {
        let fields = self.question.fields().iter().zip(&self.fields);
        fields.map(|(field, input)| {
            div()
                .flex()
                .flex_col()
                .gap(Measure::space(4.0))
                .child(Label::new(field.label().to_owned()))
                .child(Input::new(input).padding(9.0, 7.0))
        })
    }

    /// One thing more that is asked: an option to choose, or a switch.
    fn choice(&self, index: usize, choice: &Choice, cx: &mut Context<SheetView>) -> Div {
        let row = div().flex().items_center().gap(Measure::space(12.0));
        let now = self.chosen.get(index).map(String::as_str);
        let choose = move |this: &mut SheetView, id: &str, cx: &mut Context<SheetView>| {
            this.choose(index, id, cx);
        };
        if choice.options.is_empty() {
            let set = cx.listener(move |this, on: &bool, _, cx| {
                choose(this, if *on { "true" } else { "false" }, cx);
            });
            let switch = Switch::new(("choice", index), now == Some("true"));
            return row.child(switch.label(choice.label.clone()).on_change(set));
        }
        let (ids, names): (Vec<_>, Vec<_>) = choice.options.iter().cloned().unzip();
        let chosen = ids.iter().position(|id| Some(id.as_str()) == now);
        let set = cx.listener(move |this, chosen: &Option<usize>, _, cx| {
            if let Some(id) = chosen.and_then(|chosen| ids.get(chosen)) {
                choose(this, id, cx);
            }
        });
        let select = Select::new(("choice", index), names, chosen).label(choice.label.clone());
        row.child(choice.label.clone()).child(select.on_change(set))
    }
}
