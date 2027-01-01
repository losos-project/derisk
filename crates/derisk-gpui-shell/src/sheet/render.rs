//! What a dialog looks like.

use derisk_words::t;
use gpui::{
    Context, Div, IntoElement, ParentElement, Pixels, Render, Role, Stateful, Styled, Window, div,
    prelude::*, px, relative,
};
use mcsapi_components_gpui::{Input, Measure, ScrollArea, Select, Tokens};

use super::{Field, Sheet, SheetView, Style};
use crate::{bar::look::Look, overlay::Fit};
use derisk_gpui_kit::{
    frame::Frame,
    login::LoginLook,
    say::{Named, Reads},
};
use derisk_gpui_wizard::ReportPage;

/// The gap over each part of a dialog: the 3 px between any two things, and
/// what the dialog adds to them.
#[derive(Clone, Copy)]
enum Gap {
    Text = 9,
    Options = 13,
    Part = 15,
    Field = 11,
}

impl Gap {
    fn size(self) -> Pixels {
        Measure::space(f32::from(self as u8))
    }

    fn over(self, part: impl IntoElement) -> Div {
        div().flex_none().pt(self.size()).child(part)
    }

    /// Over a part that is lower on a short screen, `height` high at most.
    fn over_up_to(self, height: f32, part: impl IntoElement) -> Div {
        let gap = self.size();
        let room = div().min_h_0().max_h(px(height) + gap).pt(gap);
        room.flex().flex_col().child(part)
    }
}

impl SheetView {
    /// The size of a dialog's text.
    const TEXT: f32 = 13.0;
    /// How tall a report's page is.
    const PAPER: f32 = 380.0;
    /// How tall the options are before they scroll.
    const ROWS: f32 = 320.0;

    fn body(&self, sheet: &Sheet, t: &Tokens, cx: &mut Context<Self>) -> Div {
        let title = div().flex_none().text_size(Measure::text(18.0));
        let mut body = div()
            .flex()
            .flex_col()
            .max_h(px(sheet.height))
            .child(title.child(sheet.title.clone()));
        if !sheet.text.is_empty() {
            let text = ScrollArea::down("text")
                .hug()
                .bar_outside(10.0)
                .child(div().flex_none().child(sheet.text.clone()));
            let gap = match (sheet.style, &sheet.field) {
                (Style::Dialog, None) => Gap::Options,
                _ => Gap::Text,
            };
            body = body.child(gap.over_up_to(sheet.height, text));
        }
        if let Some(who) = Self::who(sheet, cx) {
            body = body.child(Gap::Part.over(who));
        }
        if let Some(field) = &sheet.field {
            body = body
                .child(Gap::Field.over(Input::new(&self.input).padding(9.0, 7.0)))
                .child(Gap::Text.over(Self::status(field, t)));
        }
        if let Some(form) = self.form() {
            let trouble = form.trouble().map(|line| Self::trouble(line.to_owned()));
            body = body.children(trouble.map(|line| Gap::Text.over(line)));
            let parts = form.parts(cx).into_iter();
            body = body.children(parts.map(|part| Gap::Part.over(part)));
        }
        if let Some(report) = sheet.report() {
            let look = Look::new(true, 0.0, cx);
            let page = ReportPage {
                strong: look.strong,
                filled: false,
            };
            let page = page.element(report, &self.note, cx);
            // The report scrolls; the other pages are as tall as they are.
            let page = if sheet.noted() { page } else { page.hug() };
            let page = div()
                .min_h_0()
                .flex()
                .flex_col()
                .text_color(look.ink)
                .when(sheet.noted(), |div| div.h(px(Self::PAPER)))
                .child(page);
            body = body.child(Gap::Options.over_up_to(sheet.height, page));
        }
        if !sheet.rows.is_empty() {
            let rows = self.rows(sheet, t, cx);
            body = body.child(Gap::Options.over_up_to(Self::ROWS, rows));
        }
        body.child(Gap::Part.over(self.buttons(sheet, t, cx)))
    }

    /// Whom the field authenticates: a choice when several may.
    fn who(sheet: &Sheet, cx: &mut Context<Self>) -> Option<Div> {
        let chosen = sheet.people.get(sheet.person)?;
        if sheet.people.len() == 1 {
            return Some(div().child(div().reads("who", chosen.clone())));
        }
        let this = cx.entity().downgrade();
        let select = Select::new("who", sheet.people.iter().cloned(), Some(sheet.person))
            .label(t!("Who allows it"))
            .width(sheet.width)
            .on_change(move |person, _, cx| {
                let reply = person.map(super::Reply::Person);
                let _ = this.update(cx, |this, _| reply.map(|reply| this.reply(reply)));
            });
        Some(div().child(select))
    }

    /// The line under the field, red when it reports a failure.
    fn status(field: &Field, t: &Tokens) -> Stateful<Div> {
        if field.error {
            return Self::trouble(field.status.clone());
        }
        div()
            .text_color(t.foreground)
            .reads("status", field.status.clone())
    }

    /// What went wrong.
    fn trouble(line: String) -> Stateful<Div> {
        div().text_color(gpui::rgb(0xf8_7171)).reads("status", line)
    }
}

impl Render for SheetView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(form) = self.form() {
            self.focused = form.focused_button(window, cx);
            self.moved = window.last_input_was_keyboard();
        }
        let t = Tokens::get(cx);
        let root = Frame::root(cx)
            .track_focus(&self.focus)
            .text_size(Measure::text(Self::TEXT))
            .line_height(relative(LoginLook::LEADING));
        let Some(sheet) = self.sheet.clone() else {
            return root;
        };
        let padding = sheet.style.padding();
        let title = self.window_name(sheet.id);
        let fill = match sheet.style {
            Style::Dialog => t.background,
            Style::Card => Look::new(true, 0.0, cx).fill,
        };
        root.bg(fill).p(px(padding)).child(
            div()
                .id("sheet")
                .named(Role::Dialog, sheet.title.clone())
                .aria_description(sheet.text.clone())
                .relative()
                .flex_none()
                .w(px(sheet.width))
                .child(self.body(&sheet, &t, cx))
                .child(Fit::around(padding, move || title.clone())),
        )
    }
}
