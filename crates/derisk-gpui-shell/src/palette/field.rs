//! The palette's field.

use derisk_branding::Branding;
use derisk_motion::f;
use derisk_words::t;
use gpui::{
    ClickEvent, Context, Div, InteractiveElement as _, IntoElement, ParentElement, Role,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled, TextAlign, TextRun, canvas,
    div, fill, point, px, size,
};

use super::{Body, Did, Palette, PaletteView, Press};
use crate::bar::look::Look;
use derisk_gpui_kit::say::Named;

impl PaletteView {
    /// The size of what is typed.
    pub(super) const QUERY: f32 = 18.0;

    pub(super) fn field(&mut self, palette: &Palette, look: &Look, cx: &mut Context<Self>) -> Div {
        let chat = matches!(palette.body, Body::Chat(_));
        let empty = self.input.read(cx).text().is_empty();
        let inside = palette.inside.as_ref().filter(|_| !chat);
        let branding = Branding::system();
        let name = branding.name();
        let hint: SharedString = match inside {
            _ if chat => t!("Ask %{name} to do something…", name).into(),
            Some(group) => t!("Search %{group}", group).into(),
            None => t!(
                "Search apps, windows, commands, files… or ask %{name}",
                name
            )
            .into(),
        };
        let hint = div()
            .absolute()
            .top_0()
            .whitespace_nowrap()
            .text_size(px(13.0))
            .text_color(look.ink.opacity(0.6))
            .child(hint);
        let ring = div()
            .absolute()
            .top(px(-4.0))
            .left(px(-4.0))
            .right(px(-4.0))
            .bottom(px(-4.0))
            .rounded(px(6.0))
            .border_2()
            .border_color(look.accent);
        let field = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h(px(22.0))
            .child(ring)
            .children(empty.then_some(hint))
            .child(self.input.clone())
            .children(self.flash(look, cx));
        let magic = chat.then(|| self.glyphs.show("tool-magic", 18.0, look.accent));
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.0))
            .children(magic)
            .children(inside.map(|group| self.way_out(group, look, cx)))
            .child(field)
    }

    /// The name of the open group, which goes back to every row.
    fn way_out(&self, group: &str, look: &Look, cx: &mut Context<Self>) -> Stateful<Div> {
        let accent = look.accent;
        div()
            .id("inside")
            .named(Role::Button, t!("Back from %{group}", group))
            .flex_none()
            .h(px(26.0))
            .px(px(8.0))
            .flex()
            .items_center()
            .gap(px(6.0))
            .rounded(px(8.0))
            .bg(accent.opacity(0.22))
            .hover(move |chip| chip.bg(accent.opacity(0.35)))
            .child(self.glyphs.show("go-previous", 14.0, look.ink))
            .child(group.to_owned())
            .on_click(cx.listener(|this, _: &ClickEvent, _, _| {
                this.reply(Did::Pressed(Press::Back));
            }))
    }

    /// The characters just typed, in the accent: each flashes for 4 frames,
    /// as the film's request does.
    fn flash(&mut self, look: &Look, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let old = self
            .typed
            .iter()
            .rposition(|typed| self.motion.now() - typed >= f64::from(f(4)))
            .map_or(0, |last| last + 1);
        let since = *self.typed.get(old)?;
        if self.motion.since(since, f(4), derisk_motion::ease::SMOOTH) >= 1.0 {
            return None;
        }
        let text = self.input.read(cx).text().to_owned();
        let at = text.char_indices().nth(old).map(|(at, _)| at)?;
        let (ink, back) = (look.accent, look.fill);
        let paint = canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let style = window.text_style();
                let line = |text: &str| {
                    let run = TextRun {
                        len: text.len(),
                        font: style.font(),
                        color: ink,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let text = SharedString::from(text.to_owned());
                    let shaper = window.text_system();
                    shaper.shape_line(text, px(Self::QUERY), &[run], None)
                };
                let (start, new) = (line(&text[..at]).width, line(&text[at..]));
                let mut area = bounds;
                area.origin = point(bounds.left() + start, bounds.top());
                area.size = size(new.width, bounds.size.height);
                window.paint_quad(fill(area, back));
                let height = bounds.size.height;
                let _ = new.paint(area.origin, height, TextAlign::Left, None, window, cx);
            },
        );
        Some(paint.absolute().top_0().left_0().size_full())
    }
}
