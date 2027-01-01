//! What a program asks the person through a portal: whether an app may do
//! something, and what else it wants to know for that.

mod draw;

use std::sync::Arc;

use derisk_dialogs::{Answer, Picture, Question};
use gpui::{
    App, AppContext as _, Context, Entity, FocusHandle, Focusable as _, RenderImage, Subscription,
    Window,
};
use image::{Frame, RgbaImage};
use mcsapi_components_gpui::TextInput;

use super::{ActionRole, DialogAction, Inside, Sheet, SheetView};
use derisk_words::t;

impl Sheet {
    /// The dialog that asks `question`.
    #[must_use]
    pub fn asking(question: Question) -> Self {
        let word = |own: Option<&str>, usual: &str| own.unwrap_or(usual).to_owned();
        let lines = [question.subtitle(), question.body()];
        let lines: Vec<_> = lines.into_iter().filter(|line| !line.is_empty()).collect();
        Self {
            width: 400.0,
            title: question.title().to_owned(),
            text: lines.join("\n"),
            actions: vec![
                DialogAction::new(word(question.deny(), t!("Deny")), ActionRole::Cancel),
                DialogAction::new(word(question.grant(), t!("Allow")), ActionRole::Default),
            ],
            inside: Inside::Question(Box::new(question)),
            ..Self::default()
        }
    }
}

/// The question, and what the person has set in it so far.
pub(super) struct Form {
    question: Question,
    picture: Option<Arc<RenderImage>>,
    /// A field's text as the person has it, each in the question's order.
    fields: Vec<Entity<TextInput>>,
    /// The ID of the option that is on, for each choice.
    chosen: Vec<String>,
    /// Around no and yes, to show which of them Tab has reached.
    buttons: [FocusHandle; 2],
    _edits: Vec<Subscription>,
}

impl Form {
    /// Asks `question`, which starts with the keyboard when it needs a
    /// password.
    pub(super) fn new(
        question: Question,
        window: &mut Window,
        cx: &mut Context<SheetView>,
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
        let edits = fields.iter().map(|field| {
            cx.observe(field, |this, _, cx| {
                this.typing(this.form().is_some_and(|form| form.is_typed(cx)));
                cx.notify();
            })
        });
        let edits = edits.collect();
        let mut secrets = question.fields().iter().zip(&fields);
        if let Some((_, input)) = secrets.find(|(field, _)| field.is_secret()) {
            input.update(cx, |input, cx| input.focus(window, cx));
        }
        let chosen = question.asked().iter().map(|choice| choice.chosen.clone());
        Self {
            picture: question.shown().and_then(Self::drawn),
            chosen: chosen.collect(),
            question,
            fields,
            buttons: [cx.focus_handle(), cx.focus_handle()],
            _edits: edits,
        }
    }

    /// `picture` as GPUI draws one, unless it is damaged.
    fn drawn(picture: &Picture) -> Option<Arc<RenderImage>> {
        let (width, height) = picture.size();
        let mut pixels = RgbaImage::from_raw(width, height, picture.pixels().to_vec())?;
        // GPUI wants blue first.
        for pixel in pixels.pixels_mut() {
            pixel.0.swap(0, 2);
        }
        Some(Arc::new(RenderImage::new(vec![Frame::new(pixels)])))
    }

    /// What is in the field `id`.
    fn text<'a>(&self, id: &str, cx: &'a App) -> &'a str {
        let mut fields = self.question.fields().iter().zip(&self.fields);
        let found = fields.find(|(field, _)| field.id() == id);
        found.map_or_default(|(_, input)| input.read(cx).text())
    }

    /// Whether what had to be typed twice was not typed the same.
    fn is_mistyped(&self, cx: &App) -> bool {
        let mut fields = self.question.fields().iter();
        fields.any(|field| {
            let other = field.repeats().map(|other| self.text(other, cx));
            other.is_some_and(|other| other != self.text(field.id(), cx))
        })
    }

    /// Whether the person has filled in what a yes needs.
    pub(super) fn is_complete(&self, cx: &App) -> bool {
        let mut fields = self.question.fields().iter();
        fields.all(|field| field.takes(self.text(field.id(), cx))) && !self.is_mistyped(cx)
    }

    /// Whether something is in a password's field.
    fn is_typed(&self, cx: &App) -> bool {
        let mut fields = self.question.fields().iter();
        fields.any(|field| field.is_secret() && !self.text(field.id(), cx).is_empty())
    }

    /// Whether the keyboard is in a password's field, where Enter says yes.
    pub(super) fn has_secret_focused(&self, window: &Window, cx: &App) -> bool {
        let mut fields = self.question.fields().iter().zip(&self.fields);
        fields.any(|(field, input)| {
            field.is_secret() && input.read(cx).focus_handle(cx).is_focused(window)
        })
    }

    /// What goes around the button `index`.
    pub(super) fn button(&self, index: usize) -> Option<&FocusHandle> {
        self.buttons.get(index)
    }

    /// The button that has the keyboard.
    pub(super) fn focused_button(&self, window: &Window, cx: &App) -> Option<usize> {
        let mut buttons = self.buttons.iter();
        buttons.position(|button| button.contains_focused(window, cx))
    }

    /// Has the option with the ID `option` be on for the choice `index`.
    pub(super) fn choose(&mut self, index: usize, option: &str) {
        if let Some(chosen) = self.chosen.get_mut(index) {
            option.clone_into(chosen);
        }
    }

    /// A yes, with everything as the person has it now.
    pub(super) fn answer(&self, cx: &App) -> Answer {
        let fields = self.question.fields().iter().zip(&self.fields);
        let fields = fields.map(|(field, input)| {
            let text = input.read(cx).text();
            let text = if field.is_secret() { text } else { text.trim() };
            (field.id().to_owned(), text.to_owned())
        });
        let choices = self.question.asked().iter().zip(&self.chosen);
        let choices = choices.map(|(choice, chosen)| (choice.id.clone(), chosen.clone()));
        Answer::yes(fields.collect(), choices.collect())
    }
}
