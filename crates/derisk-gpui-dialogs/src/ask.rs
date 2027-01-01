//! A question for a yes or a no: may this app use the camera?

mod draw;
mod picture;

use derisk_dialogs::{Answer, Question};
use derisk_gpui_kit::{glyph::Glyphs, walk::Walk};
use derisk_words::t;
use gpui::{AppContext as _, Context, Entity, FocusHandle, Focusable as _, Subscription, Window};
use mcsapi_components_gpui::{NativeDialog, TextInput};
use mcsapi_ui::dialog::ParentWindow;

use crate::Said;
use picture::Picture;

/// The question, and what the person has set in it so far.
pub struct Ask {
    question: Question,
    picture: Option<Picture>,
    /// A field's text as the person has it, each in the question's order.
    fields: Vec<Entity<TextInput>>,
    /// The ID of the option that is on, for each choice.
    chosen: Vec<String>,
    said: Said<Answer>,
    focus: FocusHandle,
    glyphs: Glyphs,
    _walk: Subscription,
    _edits: Vec<Subscription>,
    _enter: Subscription,
}

impl Ask {
    /// Asks `question`, with the picture in the file `picture` beside it,
    /// until the person answers or closes it.
    pub(crate) fn shown(question: Question, picture: &[u8]) -> Option<Answer> {
        let picture = Picture::read(picture);
        let parent: ParentWindow = question.window().parse().unwrap_or_default();
        let name = question.name().unwrap_or(t!("Permission")).to_owned();
        let dialog = NativeDialog::new(name).parent(parent);
        Said::in_window(dialog, move |said, window, cx| {
            let mut asking = Self::new(question, said, window, cx);
            asking.picture = picture;
            asking
        })
    }

    /// The view that asks `question` and leaves the answer in `said`.
    pub fn new(
        question: Question,
        said: Said<Answer>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let fields = question.fields().iter().map(|field| {
            cx.new(|cx| {
                let mut input = TextInput::new(cx)
                    .label(field.label().to_owned())
                    .with_text(field.value())
                    .masked(field.is_secret());
                input.set_disabled(field.is_fixed());
                input
            })
        });
        let fields: Vec<_> = fields.collect();
        // Whether there can be a yes follows what is in them.
        let edits = fields
            .iter()
            .map(|field| cx.observe(field, |_, _, cx| cx.notify()));
        let edits = edits.collect();
        // A dialog that asks for a password is there to be typed into.
        let mut secrets = question.fields().iter().zip(&fields);
        if let Some((_, input)) = secrets.find(|(field, _)| field.is_secret()) {
            input.update(cx, |input, cx| input.focus(window, cx));
        }
        let chosen = question.asked().iter().map(|choice| choice.chosen.clone());
        let chosen = chosen.collect();
        Self {
            question,
            picture: None,
            fields,
            chosen,
            said,
            focus: cx.focus_handle(),
            glyphs: Glyphs::default(),
            _walk: Walk::with_tab(window, cx),
            _edits: edits,
            _enter: Self::enter(window, cx),
        }
    }

    /// Has Enter in a password say yes. The field binds the key itself, so it
    /// is caught before that.
    fn enter(window: &Window, cx: &mut Context<Self>) -> Subscription {
        let (this, here) = (cx.weak_entity(), window.window_handle());
        cx.intercept_keystrokes(move |event, window, cx| {
            let stroke = &event.keystroke;
            let is_enter = stroke.key == "enter" && !stroke.modifiers.modified();
            if !is_enter || window.window_handle() != here {
                return;
            }
            this.update(cx, |this, cx| {
                let mut fields = this.question.fields().iter().zip(&this.fields);
                let here = |input: &Entity<TextInput>| input.focus_handle(cx).is_focused(window);
                let typed = fields.any(|(field, input)| field.is_secret() && here(input));
                if typed && this.is_complete(cx) {
                    this.grant(window, cx);
                }
            })
            .ok();
        })
    }

    /// What is in the field `id`.
    fn text<'a>(&self, id: &str, cx: &'a Context<Self>) -> &'a str {
        let mut fields = self.question.fields().iter().zip(&self.fields);
        let found = fields.find(|(field, _)| field.id() == id);
        found.map_or_default(|(_, input)| input.read(cx).text())
    }

    /// Whether what had to be typed twice was not typed the same.
    fn is_mistyped(&self, cx: &Context<Self>) -> bool {
        let mut fields = self.question.fields().iter();
        fields.any(|field| {
            let other = field.repeats().map(|other| self.text(other, cx));
            other.is_some_and(|other| other != self.text(field.id(), cx))
        })
    }

    /// Whether the person has filled in what a yes needs.
    fn is_complete(&self, cx: &Context<Self>) -> bool {
        let mut fields = self.question.fields().iter();
        fields.all(|field| field.takes(self.text(field.id(), cx))) && !self.is_mistyped(cx)
    }

    fn grant(&self, window: &mut Window, cx: &Context<Self>) {
        let fields = self.question.fields().iter().zip(&self.fields);
        let fields = fields.map(|(field, input)| {
            let text = input.read(cx).text();
            let text = if field.is_secret() { text } else { text.trim() };
            (field.id().to_owned(), text.to_owned())
        });
        let choices = self.question.asked().iter().zip(&self.chosen);
        let choices = choices.map(|(choice, chosen)| (choice.id.clone(), chosen.clone()));
        let answer = Answer::yes(fields.collect(), choices.collect());
        self.said.say(answer, window);
    }

    fn deny(&self, window: &mut Window) {
        self.said.say(Answer::no(), window);
    }
}
