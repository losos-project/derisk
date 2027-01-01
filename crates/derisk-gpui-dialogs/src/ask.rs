//! A question for a yes or a no: may this app use the camera?

mod draw;
mod picture;

use derisk_dialogs::{Answer, Question};
use derisk_gpui_kit::{glyph::Glyphs, walk::Walk};
use derisk_words::t;
use gpui::{AppContext as _, Context, Entity, FocusHandle, Subscription, Window};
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
}

impl Ask {
    /// Asks `question`, with the picture in the file `picture` beside it,
    /// until the person answers or closes it.
    pub(crate) fn shown(question: Question, picture: &[u8]) -> Option<Answer> {
        let picture = Picture::read(picture);
        let parent: ParentWindow = question.window().parse().unwrap_or_default();
        let dialog = NativeDialog::new(t!("Permission")).parent(parent);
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
                    .with_text(field.value());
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
        }
    }

    /// Whether the person has filled in what a yes needs.
    fn is_complete(&self, cx: &Context<Self>) -> bool {
        let mut fields = self.question.fields().iter().zip(&self.fields);
        fields.all(|(field, input)| field.takes(input.read(cx).text()))
    }

    fn grant(&self, window: &mut Window, cx: &Context<Self>) {
        let fields = self.question.fields().iter().zip(&self.fields);
        let fields = fields.map(|(field, input)| {
            let text = input.read(cx).text().trim().to_owned();
            (field.id().to_owned(), text)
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
