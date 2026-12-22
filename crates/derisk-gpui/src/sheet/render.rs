//! What a dialog looks like: the layout the shell's egui dialogs had.

use gpui::{
    Context, Div, IntoElement, ParentElement, Render, Styled, Window, canvas, div, prelude::*, px,
    relative, size,
};
use mcsapi_components_gpui::{Input, Select, Tokens};

use super::{Field, Sheet, Sheets, Style, view::SheetView};
use crate::{bar::look::Look, frame::Frame, login::LoginLook};

/// The gap over each part of a dialog: egui's room between widgets, 3, and
/// what the dialogs added to it.
#[derive(Clone, Copy)]
enum Gap {
    Text = 9,
    Options = 13,
    Part = 15,
    Field = 11,
}

impl Gap {
    fn over(self, part: impl IntoElement) -> Div {
        div().pt(px(f32::from(self as u8))).child(part)
    }
}

impl SheetView {
    /// The size of a dialog's text, as egui's.
    const TEXT: f32 = 13.0;

    fn body(&self, sheet: &Sheet, t: &Tokens, cx: &mut Context<Self>) -> Div {
        let mut body = div()
            .flex()
            .flex_col()
            .child(div().text_size(px(18.0)).child(sheet.title.clone()));
        if !sheet.text.is_empty() {
            let text = div().text_color(t.muted_foreground);
            let gap = match (sheet.style, &sheet.field) {
                (Style::Dialog, None) => Gap::Options,
                _ => Gap::Text,
            };
            body = body.child(gap.over(text.child(sheet.text.clone())));
        }
        if let Some(who) = self.who(sheet, cx) {
            body = body.child(Gap::Part.over(who));
        }
        if let Some(field) = &sheet.field {
            body = body
                .child(Gap::Field.over(Input::new(&self.input).padding(9.0, 7.0)))
                .child(Gap::Text.over(Self::status(field, t)));
        }
        if !sheet.rows.is_empty() {
            body = body.child(Gap::Options.over(self.rows(sheet, t, cx)));
        }
        body.child(Gap::Part.over(self.buttons(sheet, t, cx)))
    }

    /// Whom the field authenticates: a choice when several may.
    fn who(&self, sheet: &Sheet, cx: &mut Context<Self>) -> Option<Div> {
        let chosen = sheet.people.get(sheet.person)?;
        if sheet.people.len() == 1 {
            return Some(div().child(chosen.clone()));
        }
        let this = cx.entity().downgrade();
        let select = Select::new("who", sheet.people.iter().cloned(), Some(sheet.person))
            .width(sheet.width)
            .on_change(move |person, _, cx| {
                let reply = person.map(super::Reply::Person);
                let _ = this.update(cx, |this, _| reply.map(|reply| this.reply(reply)));
            });
        Some(div().child(select))
    }

    /// The line under the field, red when it reports a failure.
    fn status(field: &Field, t: &Tokens) -> Div {
        let color = if field.error {
            gpui::rgb(0xf8_7171).into()
        } else {
            t.foreground
        };
        div().text_color(color).child(field.status.clone())
    }

    /// Makes the window as tall as what is in it, then says so in its title,
    /// so the session shows no picture of the wrong size.
    fn fit(id: u64, padding: f32) -> impl IntoElement {
        canvas(
            move |bounds, window, cx| {
                let wanted = bounds.size.height + px(2.0 * padding);
                let width = bounds.size.width + px(2.0 * padding);
                let now = window.viewport_size();
                if (now.height - wanted).abs() > px(0.5) || (now.width - width).abs() > px(0.5) {
                    window.resize(size(width, wanted));
                } else if window.window_title() != Sheets::title(id) {
                    // Once this picture is out.
                    window.defer(cx, move |window, _| {
                        window.set_window_title(&Sheets::title(id));
                    });
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_full()
    }
}

impl Render for SheetView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Tokens::get(cx);
        let root = Frame::root(cx)
            .track_focus(&self.focus)
            .text_size(px(Self::TEXT))
            .line_height(relative(LoginLook::LEADING));
        let Some(sheet) = self.sheet.clone() else {
            return root;
        };
        let padding = sheet.style.padding();
        let fill = match sheet.style {
            Style::Dialog => t.background,
            Style::Card => Look::new(true, 0.0, cx).fill,
        };
        root.bg(fill).p(px(padding)).child(
            div()
                .relative()
                .flex_none()
                .w(px(sheet.width))
                .child(self.body(&sheet, &t, cx))
                .child(Self::fit(sheet.id, padding)),
        )
    }
}
