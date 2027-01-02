//! A dialog's rows and buttons.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    Stateful, StatefulInteractiveElement as _, Styled, div, prelude::FluentBuilder as _, px, rgb,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Measure, ScrollArea, Tokens};

use super::{ActionRole, Sheet, Style, view::SheetView};
use derisk_gpui_kit::say::Named;

impl SheetView {
    /// The options, the picked one highlighted. A double click picks it and
    /// presses the default button.
    pub(super) fn rows(&self, sheet: &Sheet, t: &Tokens, cx: &mut Context<Self>) -> ScrollArea {
        let rows = sheet.rows.iter().enumerate().map(|(index, row)| {
            let (picked, hover) = (index == self.row, t.card);
            div()
                .id(index)
                .named(Role::ListBoxOption, row.label.clone())
                .aria_selected(picked)
                .when_some(row.detail.clone(), |line, detail| {
                    line.aria_description(detail)
                })
                .h(Measure::control(44.0))
                .flex_none()
                .px(Measure::space(12.0))
                .pt(Measure::space(6.0))
                .rounded(px(6.0))
                .when(picked, |row| row.bg(t.primary.opacity(0.35)))
                .when(!picked, |row| row.hover(move |row| row.bg(hover)))
                .child(
                    div()
                        .truncate()
                        .text_size(Measure::text(14.0))
                        .child(row.label.clone()),
                )
                .children(row.detail.clone().map(|detail| {
                    div()
                        .truncate()
                        .pt(px(2.0))
                        .text_size(Measure::text(12.0))
                        .child(detail)
                }))
                .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                    this.row = index;
                    if event.click_count() == 2 {
                        this.press_role(ActionRole::Default, cx);
                    }
                    cx.notify();
                }))
        });
        ScrollArea::down("rows")
            .hug()
            .track(&self.list)
            .named(Role::ListBox, sheet.title.clone())
            .gap(Measure::space(3.0))
            .children(rows)
    }

    /// The buttons, where the sheet's style has them.
    pub(super) fn buttons(
        &self,
        sheet: &Sheet,
        t: &Tokens,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        // Its own, since the rows are numbered too.
        let mut row = div().id("buttons").flex().gap(Measure::space(8.0));
        for (index, action) in sheet.actions.iter().enumerate() {
            let label = action.label.clone();
            let focused = self.focused == Some(index);
            row = match sheet.style {
                Style::Dialog => row.child(self.dialog_button(index, label, action.role, t, cx)),
                Style::Card => {
                    row.child(Self::card_button(index, label, action.role, focused, t, cx))
                }
            };
        }
        match sheet.style {
            Style::Dialog => row.justify_end(),
            Style::Card => row,
        }
    }

    fn dialog_button(
        &self,
        index: usize,
        label: String,
        role: ActionRole,
        t: &Tokens,
        cx: &mut Context<Self>,
    ) -> Div {
        let variant = match role {
            ActionRole::Default => ButtonVariant::Default,
            ActionRole::Cancel => ButtonVariant::Outline,
            ActionRole::Other => ButtonVariant::Ghost,
        };
        let whole = self.form().is_none_or(|form| form.is_complete(cx));
        let this = cx.entity().downgrade();
        let button = Button::new(label)
            .id(index)
            .variant(variant)
            .enabled(role != ActionRole::Default || whole)
            .on_click(move |_, _, cx| {
                let _ = this.update(cx, |this, cx| this.press(index, cx));
            });
        let ring = self.moved && self.focused == Some(index);
        let around = self.form().and_then(|form| form.button(index));
        div()
            .relative()
            .when_some(around, InteractiveElement::track_focus)
            .child(button)
            .children(ring.then(|| Self::ring(t)))
    }

    fn card_button(
        index: usize,
        label: String,
        role: ActionRole,
        focused: bool,
        t: &Tokens,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (fill, ink) = match role {
            ActionRole::Default => (rgb(0xb9_1c1c).into(), gpui::white()),
            _ => (t.secondary, t.foreground),
        };
        div()
            .id(index)
            .named(Role::Button, label.clone())
            .h(px(18.0))
            .px(Measure::space(4.0))
            .flex()
            .items_center()
            .rounded(px(2.0))
            .bg(fill)
            .text_color(ink)
            .font_weight(FontWeight::NORMAL)
            .border_1()
            .border_color(if focused { t.foreground } else { fill })
            .child(label)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.press(index, cx)))
    }

    /// Shows where Tab moved the focus.
    fn ring(t: &Tokens) -> Div {
        div()
            .absolute()
            .top(px(-3.0))
            .left(px(-3.0))
            .right(px(-3.0))
            .bottom(px(-3.0))
            .rounded(t.radius + px(3.0))
            .border_2()
            .border_color(t.ring)
    }
}
