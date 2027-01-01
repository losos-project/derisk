//! What a key just did, drawn by GPUI inside the compositor: the keyboard
//! layout typed in now, or the volume and how loud it is.

use std::time::Duration;

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div};
use mcsapi_components_gpui::{Osd, Tokens};

use crate::overlay::{Answers, Fit, Overlay, Title};
use derisk_gpui_kit::{frame::Frame, glyph::Glyphs, login::LoginLook};

/// What it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Told {
    icon: &'static str,
    text: String,
    level: Option<u8>,
}

impl Told {
    /// `text` after the symbolic icon `icon`.
    pub fn new(icon: &'static str, text: impl Into<String>) -> Self {
        Self {
            icon,
            text: text.into(),
            level: None,
        }
    }

    /// With a bar after it that is full to `percent`.
    #[must_use]
    pub fn level(mut self, percent: u8) -> Self {
        self.level = Some(percent);
        self
    }
}

/// The window's root.
#[derive(Default)]
pub struct OsdView {
    told: Option<Told>,
    glyphs: Glyphs,
}

impl Overlay for OsdView {
    type Ask = Told;
    type Reply = ();

    fn name() -> &'static str {
        "osd"
    }

    fn new(_: Answers<()>, _: &mut Context<Self>) -> Self {
        Self::default()
    }

    fn show(&mut self, told: Option<Told>, _: &mut Window, cx: &mut Context<Self>) {
        self.told = told;
        cx.notify();
    }
}

impl OsdView {
    /// How long it stays after the last key.
    #[must_use]
    pub const fn stays() -> Duration {
        Osd::STAYS
    }

    /// The title of the window once `told` is in it.
    #[must_use]
    pub fn title(told: &Told) -> String {
        Title::of::<Self>(&format!("{told:?}"))
    }
}

impl Render for OsdView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = Frame::root(cx);
        let Some(told) = self.told.clone() else {
            return root;
        };
        let t = Tokens::get(cx);
        let icon = self.glyphs.show(told.icon, 20.0, t.foreground);
        let osd = Osd::new(told.text.clone()).icon(icon);
        let osd = match told.level {
            Some(level) => osd.level(f32::from(level) / 100.0),
            None => osd,
        };
        root.items_start()
            .bg(t.card)
            .line_height(gpui::relative(LoginLook::LEADING))
            .child(
                div()
                    .relative()
                    .flex_none()
                    .child(osd)
                    .child(Fit::around(0.0, move || Self::title(&told))),
            )
    }
}
