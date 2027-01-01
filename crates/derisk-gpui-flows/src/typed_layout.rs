//! The keyboard layout a password is typed in, on the login and the lock
//! screen: a line under the field where there are several, and the on-screen
//! display when a key switches it.

use std::path::Path;

use derisk_gpui_kit::glyph::Glyphs;
use derisk_install::locale::{X11_KEYBOARD_CONF, saved_keyboard};
use gpui::{
    App, Context, IntoElement, ParentElement, Render, SharedString, Styled, Subscription, Window,
    div,
};
use mcsapi_components_gpui::{Measure, Osd, OsdHost, Tokens};

/// The line, which follows the layout.
pub struct TypedLayout {
    /// What the layout is called, once the compositor sent the keymap.
    name: Option<SharedString>,
    several: bool,
    glyphs: Glyphs,
    _changes: Subscription,
}

impl TypedLayout {
    /// The symbolic icon of a keyboard.
    const fn icon() -> &'static str {
        "input-keyboard"
    }

    /// Follows the layout from now on.
    pub fn new(cx: &mut Context<Self>) -> Self {
        let this = cx.entity().downgrade();
        let changes = cx.on_keyboard_layout_change(move |cx| {
            let _ = this.update(cx, Self::changed);
        });
        Self {
            name: Self::current(cx),
            several: Self::several(),
            glyphs: Glyphs::default(),
            _changes: changes,
        }
    }

    /// Whether there are several: as saved, or as xkbcommon was told to
    /// start with.
    fn several() -> bool {
        let told = std::env::var("XKB_DEFAULT_LAYOUT").is_ok_and(|all| all.contains(','));
        told || saved_keyboard(Path::new(X11_KEYBOARD_CONF)).groups().len() > 1
    }

    fn current(cx: &App) -> Option<SharedString> {
        let name = cx.keyboard_layout().name().to_owned();
        // What GPUI calls it until the compositor sent one.
        (name != "unknown").then(|| name.into())
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        let now = Self::current(cx);
        if now == self.name {
            return;
        }
        // The first one is what the screen starts in: no key switched it.
        let before = std::mem::replace(&mut self.name, now.clone());
        if let (Some(_), Some(name)) = (before, now) {
            self.several = true;
            OsdHost::show(cx, move |cx| {
                let icon = Glyphs::default().show(Self::icon(), 20.0, Tokens::get(cx).foreground);
                Osd::new(name.clone()).icon(icon)
            });
        }
        cx.notify();
    }
}

impl Render for TypedLayout {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ink = Tokens::get(cx).foreground;
        let line = div().flex_none().flex().items_center().justify_center();
        let name = self.name.clone().filter(|_| self.several);
        line.children(name.map(|name| {
            div()
                .pt(Measure::space(8.0))
                .flex()
                .items_center()
                .gap(Measure::space(6.0))
                .text_size(Measure::text(14.0))
                .text_color(ink)
                .child(self.glyphs.show(Self::icon(), 16.0, ink))
                .child(name)
        }))
    }
}
