//! The palette's state between frames.

use derisk_words::t;
use gpui::{AnyWindowHandle, AppContext as _, Context, Entity, ScrollHandle, Subscription, Window};
use mcsapi_components_gpui::TextInput;

use super::{Body, Did, Palette, Place, Reply, Row};
use crate::overlay::{Answers, Hand, Motion, Overlay, Title};
use derisk_gpui_kit::glyph::Glyphs;

/// The window's root: what the session says, and the field.
pub struct PaletteView {
    pub(super) palette: Option<Palette>,
    pub(super) input: Entity<TextInput>,
    /// When each character in the field was typed.
    pub(super) typed: Vec<f64>,
    pub(super) hand: Hand,
    /// Whether an arrow moved the choice, which the list then follows.
    pub(super) stepped: bool,
    pub(super) window: Option<AnyWindowHandle>,
    pub(super) motion: Motion,
    pub(super) glyphs: Glyphs,
    pub(super) list: ScrollHandle,
    /// What the session knows is in the field.
    text: String,
    revision: u64,
    answers: Answers<Reply>,
    _typed: Subscription,
    _keys: Subscription,
}

impl Overlay for PaletteView {
    type Ask = Palette;
    type Reply = Reply;

    fn name() -> &'static str {
        "palette"
    }

    fn new(answers: Answers<Reply>, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            TextInput::new(cx)
                .label(t!("Search"))
                .text_size(Self::QUERY)
        });
        Self {
            palette: None,
            typed: Vec::new(),
            hand: Hand::Agent,
            stepped: false,
            window: None,
            motion: Motion::default(),
            glyphs: Glyphs::default(),
            list: ScrollHandle::new(),
            text: String::new(),
            revision: 0,
            answers,
            _typed: cx.observe(&input, |this, _, cx| this.edited(cx)),
            _keys: Self::watch_keys(cx),
            input,
        }
    }

    fn show(&mut self, palette: Option<Palette>, window: &mut Window, cx: &mut Context<Self>) {
        self.window = Some(window.window_handle());
        if let Some(palette) = &palette {
            if self.revision != palette.revision {
                self.revision = palette.revision;
                self.text.clone_from(&palette.query);
                self.typed = vec![0.0; self.text.chars().count()];
                let text = self.text.clone();
                self.input.update(cx, |input, cx| input.set_text(text, cx));
            }
            self.input.update(cx, |input, cx| input.focus(window, cx));
        }
        self.follow(palette.as_ref());
        self.palette = palette;
        cx.notify();
    }
}

impl PaletteView {
    /// The title of the window once `revision` is drawn in it.
    #[must_use]
    pub fn title(revision: u64) -> String {
        Title::of::<Self>(&revision.to_string())
    }

    /// Which revision is drawn in the window with this `title`.
    #[must_use]
    pub fn revision(title: &str) -> Option<u64> {
        Title::state::<Self>(title)?.parse().ok()
    }

    /// Scrolls to what an arrow picked, folded or opened, and to a conversation's
    /// new end.
    fn follow(&mut self, new: Option<&Palette>) {
        let old = self.palette.as_ref().map(|palette| &palette.body);
        match (old, new.map(|palette| &palette.body)) {
            (Some(Body::Search(old_rows, old)), Some(Body::Search(rows, new))) => {
                if Self::opened(old_rows, rows, *new) {
                    let shown = Place::shown(rows, *new);
                    self.list.scroll_to_item(Self::child(rows, shown));
                } else if old != new && std::mem::take(&mut self.stepped) {
                    self.list.scroll_to_item(Self::child(rows, *new));
                }
            }
            (Some(Body::Chat(old)), Some(Body::Chat(new))) if old.turns == new.turns => {}
            (_, Some(Body::Chat(_))) => self.list.scroll_to_bottom(),
            _ => {}
        }
    }

    /// Whether the picked one of `rows` was folded in `old`.
    fn opened(old: &[Row], rows: &[Row], picked: usize) -> bool {
        let open = rows.get(picked).filter(|row| row.place == Place::Open);
        open.is_some_and(|open| {
            old.iter()
                .any(|row| row.key == open.key && row.place == Place::Folded)
        })
    }

    /// The field changed, or only its cursor. A `?` in front opens the
    /// conversation, which is where the session takes the rest.
    fn edited(&mut self, cx: &mut Context<Self>) {
        let text = self.input.read(cx).text().to_owned();
        if text == self.text {
            return;
        }
        self.reply(Did::Typed(text.clone()));
        // What is found for it is listed from the top.
        self.list.set_offset(gpui::Point::default());
        let search = matches!(&self.palette, Some(p) if matches!(p.body, Body::Search(..)));
        let request = text.trim_start().strip_prefix('?').filter(|_| search);
        request
            .map_or(text.as_str(), str::trim_start)
            .clone_into(&mut self.text);
        if request.is_some() {
            let text = self.text.clone();
            self.input.update(cx, |input, cx| input.set_text(text, cx));
        }
        let now = self.motion.now();
        self.typed.resize(self.text.chars().count(), now);
        cx.notify();
    }

    /// Tells the session what was done.
    pub(super) fn reply(&self, did: Did) {
        (self.answers)(Reply {
            hand: self.hand,
            revision: self.revision,
            did,
        });
    }
}
