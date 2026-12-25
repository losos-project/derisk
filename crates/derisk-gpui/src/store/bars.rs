//! The bars: the header every page has, the line along the bottom, and what
//! a page shows before the catalogue is here.

use gpui::{AnyElement, App, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, Progress, ScrollArea, Spinner, Tokens};

use super::Store;
use crate::frame::{Frame, Page};

impl Store {
    /// A page: its title and what it holds, with the search field and Back
    /// at the right as every page has them, over what is `above` the list and
    /// `body`, which scrolls by itself.
    pub(super) fn shell(
        &self,
        phone: bool,
        title: &str,
        description: &str,
        above: Option<AnyElement>,
        body: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let search = div()
            .w(px(if phone { 180.0 } else { 220.0 }))
            .child(Input::new(&self.search))
            .into_any_element();
        let back = Button::new("Back")
            .variant(ButtonVariant::Outline)
            .enabled(!self.model.history.is_empty())
            .on_click(cx.listener(|this, _, _, cx| this.back(cx)))
            .into_any_element();
        let header = Frame::header(
            cx,
            phone,
            title.to_owned(),
            description.to_owned(),
            vec![search, back],
        );
        // The list's own bar is beside the page, so the page reaches there.
        let list = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .children(above)
            .child(Frame::list(body).min_h(px(Self::LIST)));
        let content = ScrollArea::down("store-page")
            .gap(px(12.0))
            .pr(px(Frame::BESIDE))
            .child(header)
            .child(list);
        let content = div()
            .flex_1()
            .min_h_0()
            .mr(px(-Frame::BESIDE))
            .flex()
            .child(content);
        Page::new().wide().show(phone, content).into_any_element()
    }

    /// What the store is doing, or what it did, along the bottom, with
    /// Refresh at the right as Settings has Save.
    pub(super) fn status_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let model = &self.model;
        let mut status: Vec<AnyElement> = Vec::new();
        if let Some(doing) = &model.doing {
            status.push(Spinner::new().into_any_element());
            status.push(div().child(doing.clone()).into_any_element());
            if let Some(progress) = model.progress {
                status.push(Progress::new(progress).width(160.0).into_any_element());
            }
            if !model.line.is_empty() {
                status.push(
                    Frame::note(cx, model.line.clone())
                        .truncate()
                        .into_any_element(),
                );
            }
        } else {
            status.push(
                match &model.status {
                    Some(Ok(message)) => div().child(message.clone()),
                    Some(Err(error)) => div().text_color(t.destructive).child(error.clone()),
                    None => Frame::note(cx, "Apps from Flathub"),
                }
                // One line, which the bar scrolls: a reason is read nowhere else.
                .flex_none()
                .whitespace_nowrap()
                .into_any_element(),
            );
        }
        let mut buttons = Vec::new();
        if model.status.is_some() && model.doing.is_none() {
            buttons.push(
                Button::new("Dismiss")
                    .variant(ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.model.status = None;
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        if model.stoppable {
            buttons.push(
                Button::new("Cancel")
                    .id("cancel-order")
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.model.cancel();
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        buttons.push(
            Button::new("Refresh")
                .variant(ButtonVariant::Outline)
                .enabled(model.doing.is_none())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model.refresh();
                    cx.notify();
                }))
                .into_any_element(),
        );
        Frame::action_bar(cx, status, buttons).into_any_element()
    }

    /// What a page shows in place of its apps when there are none.
    pub(super) fn message(cx: &App, title: &'static str, why: String) -> AnyElement {
        let card = Frame::card(cx).child(Frame::empty(cx, title, why));
        Self::scroller("message").child(card).into_any_element()
    }

    /// What a page shows until the catalogue is here: a card saying it is
    /// being read, or why it could not be.
    pub(super) fn pending(&self, cx: &mut Context<Self>) -> AnyElement {
        let card = Frame::card(cx);
        let card = match &self.model.catalog_error {
            Some(error) => card
                .flex()
                .flex_col()
                .items_center()
                .child(Frame::empty(
                    cx,
                    "Flathub's catalogue could not be read",
                    error.clone(),
                ))
                .child(
                    div().pb(px(24.0)).child(
                        Button::new("Try again")
                            .enabled(self.model.doing.is_none())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.model.refresh();
                                cx.notify();
                            })),
                    ),
                ),
            None => card
                .flex()
                .items_center()
                .justify_center()
                .gap(px(10.0))
                .p(px(24.0))
                .child(Spinner::new())
                .child(
                    self.model
                        .doing
                        .clone()
                        .unwrap_or_else(|| "Reading Flathub's catalogue".to_owned()),
                ),
        };
        Self::scroller("pending").child(card).into_any_element()
    }
}
