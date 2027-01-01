//! The dialog's state between frames.

use derisk_words::t;
use gpui::{AppContext as _, Context, Entity, FocusHandle, ScrollHandle, Subscription, Window};
use mcsapi_components_gpui::TextInput;

use super::{Field, Reply, Sheet, form::Form};
use crate::overlay::{Answers, Overlay, Title};
use derisk_gpui_wizard::Field as Note;

/// The window's root: the sheet on it, and what the person did so far.
pub struct SheetView {
    pub(super) sheet: Option<Sheet>,
    /// The row picked.
    pub(super) row: usize,
    /// Where the rows are scrolled to.
    pub(super) list: ScrollHandle,
    /// The button Enter presses.
    pub(super) focused: Option<usize>,
    /// Whether Tab moved the focus, which then shows.
    pub(super) moved: bool,
    pub(super) input: Entity<TextInput>,
    /// What a program asks, as far as it is filled in.
    form: Option<Form>,
    /// The person's words on a report.
    pub(super) note: Note,
    pub(super) focus: FocusHandle,
    answers: Answers<(u64, Reply)>,
    /// What its window is called, where that is not the session's.
    name: Option<String>,
    typing: bool,
    /// What the field was made for: another question gets another field.
    field: Field,
    typed: Subscription,
    _keys: Subscription,
}

impl Overlay for SheetView {
    type Ask = Sheet;
    /// The number of the sheet it was done to comes first.
    type Reply = (u64, Reply);

    fn name() -> &'static str {
        "sheet"
    }

    fn new(answers: Answers<Self::Reply>, cx: &mut Context<Self>) -> Self {
        let (input, typed) = Self::field(&Field::default(), cx);
        Self {
            sheet: None,
            row: 0,
            list: ScrollHandle::new(),
            focused: None,
            moved: false,
            focus: cx.focus_handle(),
            input,
            form: None,
            note: Self::note(cx),
            answers,
            name: None,
            typing: false,
            field: Field::default(),
            typed,
            _keys: Self::watch_keys(cx),
        }
    }

    /// Shows `sheet`: the same question keeps what was typed and picked.
    fn show(&mut self, sheet: Option<Sheet>, window: &mut Window, cx: &mut Context<Self>) {
        let same = matches!((&self.sheet, &sheet), (Some(old), Some(new)) if old.id == new.id);
        if !same {
            self.row = 0;
            self.list.set_offset(gpui::Point::default());
            self.note = Self::note(cx);
        }
        let actions = |sheet: &Option<Sheet>| sheet.as_ref().map(|sheet| sheet.actions.clone());
        if !same || actions(&self.sheet) != actions(&sheet) {
            self.moved = false;
            self.focused = sheet.as_ref().and_then(Sheet::first_focus);
        }
        let field = sheet.as_ref().and_then(|sheet| sheet.field.clone());
        let field = field.unwrap_or_default();
        if !same || (&field.hint, field.secret) != (&self.field.hint, self.field.secret) {
            self.typing(false);
            (self.input, self.typed) = Self::field(&field, cx);
        }
        let editable = field.editable;
        self.input
            .update(cx, |input, _| input.set_disabled(!editable));
        self.field = field;
        // The field is all that takes typing; without one the buttons have
        // the keys, and a window with nothing focused would get none.
        if editable {
            self.input.update(cx, |input, cx| input.focus(window, cx));
        } else if sheet.as_ref().is_some_and(Sheet::noted) {
            self.note.focus(window, cx);
        } else if !same || sheet.as_ref().is_none_or(|sheet| sheet.asked().is_none()) {
            window.focus(&self.focus, cx);
        }
        if !same {
            let asked = sheet.as_ref().and_then(|sheet| sheet.asked().cloned());
            self.form = asked.map(|asked| Form::new(asked, window, cx));
        }
        self.sheet = sheet;
        cx.notify();
    }
}

impl SheetView {
    /// Has its window be called `name`: it is one of its own, and not the
    /// session's.
    #[must_use]
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The title of the window once sheet `id` is drawn in it.
    #[must_use]
    pub fn title(id: u64) -> String {
        Title::of::<Self>(&id.to_string())
    }

    /// What its window is called while sheet `id` is drawn in it.
    pub(super) fn window_name(&self, id: u64) -> String {
        self.name.clone().unwrap_or_else(|| Self::title(id))
    }

    /// What a program asks, as far as it is filled in.
    pub(super) fn form(&self) -> Option<&Form> {
        self.form.as_ref()
    }

    /// Sets what a program asks for at `index` to the option `id`.
    pub(super) fn choose(&mut self, index: usize, id: &str, cx: &mut Context<Self>) {
        if let Some(form) = &mut self.form {
            form.choose(index, id);
        }
        cx.notify();
    }

    /// An empty note for a report.
    fn note(cx: &mut Context<Self>) -> Note {
        Note::note(t!("What were you doing? (optional)"), 2, cx)
    }

    /// An empty field for `field`, and what watches it.
    fn field(field: &Field, cx: &mut Context<Self>) -> (Entity<TextInput>, Subscription) {
        let input = cx.new(|cx| {
            TextInput::new(cx)
                .text_size(18.0)
                .placeholder(field.hint.clone())
                .label(field.hint.clone())
                .masked(field.secret)
        });
        let typed = cx.observe(&input, |this, input, cx| {
            this.typing(!input.read(cx).text().is_empty());
            cx.notify();
        });
        (input, typed)
    }

    /// Tells the session when the field stops or starts being empty.
    pub(super) fn typing(&mut self, typing: bool) {
        if self.typing != typing {
            self.typing = typing;
            self.reply(Reply::Typing(typing));
        }
    }

    /// Tells the session what the person did to the sheet on screen.
    pub(super) fn reply(&self, reply: Reply) {
        if let Some(sheet) = &self.sheet {
            (self.answers)((sheet.id, reply));
        }
    }
}
