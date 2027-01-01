//! The question as it is drawn.

use derisk_dialogs::Choice;
use derisk_gpui_kit::Question as Layout;
use derisk_words::t;
use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement as _, Render, Styled as _, Window, div,
    img, px,
};
use mcsapi_components_gpui::{
    Button, ButtonVariant, Input, Label, Measure, NativeDialog, Select, Switch, Tokens,
};

use super::Ask;
use crate::told::Told;

impl Ask {
    /// How wide the icon is, in pixels.
    const fn icon_size() -> f32 {
        48.0
    }

    /// The app's own picture, or the icon that was named.
    fn icon(&self, tokens: &Tokens) -> Option<AnyElement> {
        let size = Self::icon_size();
        if let Some(picture) = &self.picture {
            let picture = img(picture.source()).flex_none().size(px(size));
            return Some(picture.into_any_element());
        }
        let name = self.question.icon_name()?;
        // A symbolic icon is a shape in the colour of the text.
        if let Some(name) = name.strip_suffix("-symbolic") {
            return Some(self.glyphs.show(name, size, tokens.foreground));
        }
        self.glyphs.picture(name, size)
    }

    /// The question, and why the app asks.
    fn heading(&self, tokens: &Tokens) -> Div {
        let question = &self.question;
        let lines = [("subtitle", question.subtitle()), ("body", question.body())];
        let lines = lines.into_iter().filter(|(_, line)| !line.is_empty());
        let lines = lines.map(|(id, line)| Told::text(tokens, id, line));
        let trouble = question.trouble().map(|line| {
            let line = Told::text(tokens, "trouble", line);
            line.text_color(tokens.destructive)
        });
        let text = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(Measure::space(8.0))
            .child(Told::title(tokens, question.title()))
            .children(lines)
            .children(trouble);
        div()
            .flex()
            .gap(Measure::space(16.0))
            .children(self.icon(tokens))
            .child(text)
    }

    fn fields(&self) -> impl Iterator<Item = Div> {
        let fields = self.question.fields().iter().zip(&self.fields);
        fields.map(|(field, input)| {
            div()
                .flex()
                .flex_col()
                .gap(Measure::space(4.0))
                .child(Label::new(field.label().to_owned()))
                .child(Input::new(input))
        })
    }

    /// One thing more that is asked: an option to choose, or a switch.
    fn choice(&self, index: usize, choice: &Choice, cx: &mut Context<Self>) -> Div {
        let row = div().flex().items_center().gap(Measure::space(12.0));
        let now = self.chosen.get(index).map(String::as_str);
        if choice.options.is_empty() {
            let set = cx.listener(move |this, on: &bool, _, cx| {
                this.choose(index, if *on { "true" } else { "false" }, cx);
            });
            let switch = Switch::new(("choice", index), now == Some("true"));
            return row.child(switch.label(choice.label.clone()).on_change(set));
        }
        let (ids, names): (Vec<_>, Vec<_>) = choice.options.iter().cloned().unzip();
        let chosen = ids.iter().position(|id| Some(id.as_str()) == now);
        let set = cx.listener(move |this, chosen: &Option<usize>, _, cx| {
            if let Some(id) = chosen.and_then(|chosen| ids.get(chosen)) {
                this.choose(index, id, cx);
            }
        });
        let select = Select::new(("choice", index), names, chosen).label(choice.label.clone());
        row.child(choice.label.clone()).child(select.on_change(set))
    }

    fn choose(&mut self, index: usize, option: &str, cx: &mut Context<Self>) {
        if let Some(chosen) = self.chosen.get_mut(index) {
            option.clone_into(chosen);
        }
        cx.notify();
    }

    /// No, and yes. Neither is for Enter until Tab has brought it there.
    fn buttons(&self, cx: &mut Context<Self>) -> Div {
        let word = |own: Option<&str>, usual: &str| own.unwrap_or(usual).to_owned();
        let no = Button::new(word(self.question.deny(), t!("Deny")))
            .id("deny")
            .variant(ButtonVariant::Outline)
            .on_click(cx.listener(|this, _, window, _| this.deny(window)));
        let yes = Button::new(word(self.question.grant(), t!("Allow")))
            .id("grant")
            .enabled(self.is_complete(cx))
            .on_click(cx.listener(|this, _, window, cx| this.grant(window, cx)));
        Layout::buttons().child(no).child(yes)
    }
}

impl Render for Ask {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = Tokens::get(cx);
        let choices = self.question.asked().iter().enumerate();
        let choices = choices.map(|(index, choice)| self.choice(index, choice, cx));
        let choices: Vec<_> = choices.collect();
        let content = div()
            .flex()
            .flex_col()
            .gap(Measure::space(16.0))
            .child(self.heading(&tokens))
            .children(self.fields())
            .children(choices)
            .child(self.buttons(cx));
        let this = cx.weak_entity();
        NativeDialog::frame(window, cx, &self.focus, content, move |window, cx| {
            this.update(cx, |this, _| this.deny(window)).ok();
        })
    }
}
