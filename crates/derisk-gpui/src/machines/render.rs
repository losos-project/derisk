//! Drawing the app: machines beside the page, over the action bar.

use derisk_machines::Machine;
use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, Render, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Spinner, Tokens};

use super::Machines;
use crate::frame::{Frame, Page};

impl Render for Machines {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = Frame::is_phone(window);
        let content = if let Some(why) = self.model.unavailable.clone() {
            Frame::unavailable(cx, phone, "Machines", "Machines are not available", why)
                .into_any_element()
        } else if self.model.form.is_some() {
            self.form_page(phone, cx)
        } else {
            self.machine_page(phone, cx)
        };
        let page = Page::new().show(phone, content);
        // With no machine to list and none to make yet, the sidebar would
        // be an empty column; the page says why instead.
        let body = if !self.model.has_sidebar() {
            div().size_full().flex().child(page)
        } else if phone {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(self.sidebar(phone, cx))
                .child(page)
        } else {
            div()
                .size_full()
                .flex()
                .child(self.sidebar(phone, cx))
                .child(page)
        };
        Frame::root(cx)
            .child(div().flex_1().min_h_0().child(body))
            .child(self.action_bar(cx))
    }
}

impl Machines {
    /// The machines, each marked in its label's colour, and New machine.
    fn sidebar(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let creating = self.model.form.is_some();
        let shown = self.model.shown().map(|m| m.name);
        let mut entries: Vec<AnyElement> = self
            .model
            .machines
            .iter()
            .map(|machine: &Machine| {
                let name = machine.name.clone();
                let open = !creating && shown.as_ref() == Some(&name);
                Frame::nav_item(
                    cx,
                    SharedString::from(format!("machine-{}", machine.name)),
                    open,
                )
                .child(Frame::dot(Frame::colour(machine.label.rgb()), 10.0))
                .child(machine.name.clone())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model.selected = Some(name.clone());
                    this.model.form = None;
                    cx.notify();
                }))
                .into_any_element()
            })
            .collect();
        if self.model.can_create() || creating {
            entries.push(
                Frame::nav_entry(cx, "new-machine", "New machine", creating)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.model.form.is_none() {
                            this.open_form(cx);
                        }
                    }))
                    .into_any_element(),
            );
        }
        Frame::navigation(cx, phone, "Your machines", entries)
    }

    /// What the machines are doing along the bottom, in words rather than
    /// pm's lines, with New machine at its right.
    fn action_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let mut status: Vec<AnyElement> = Vec::new();
        if let Some(busy) = &self.model.busy {
            status.push(Spinner::new().into_any_element());
            status.push(div().child(busy.clone()).into_any_element());
            // pm's latest line, quietly, so a slow step shows it moves
            // without the bar reading like a log.
            if let Some(line) = self.model.log.last() {
                status.push(Frame::note(cx, line.clone()).into_any_element());
            }
        } else {
            match &self.model.status {
                Some(Ok(done)) => status.push(div().child(done.clone()).into_any_element()),
                Some(Err(error)) => status.push(
                    div()
                        .text_color(t.destructive)
                        .child(error.clone())
                        .into_any_element(),
                ),
                None => status.push(Frame::note(cx, self.model.count_text()).into_any_element()),
            }
        }
        let mut buttons = Vec::new();
        if self.model.status.is_some() && self.model.busy.is_none() {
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
        let can_create = self.model.can_create() && self.model.form.is_none();
        buttons.push(
            Button::new("New machine")
                .enabled(can_create)
                .on_click(cx.listener(|this, _, _, cx| this.open_form(cx)))
                .into_any_element(),
        );
        Frame::action_bar(cx, status, buttons).into_any_element()
    }

    /// Setting pm's libvirt plugin up, as a card over the page while it
    /// is not.
    pub(super) fn plugin_card(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.model.plugin.paths()?;
        let text = if matches!(
            self.model.plugin,
            derisk_machines::setup::Plugin::Outdated { .. }
        ) {
            "An update brought a new version of pm's libvirt plugin. Set it up again to sign \
             the new one with your key."
        } else {
            "pm makes and removes machines through its libvirt plugin, which it runs only once \
             you have signed it with your own key. Setting it up copies the plugin into your \
             pm plugins and signs it, making you a key if you have none."
        };
        let body = Frame::body()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Set pm up for machines"),
            )
            .child(Frame::note(cx, text))
            .child(
                div().pt(px(4.0)).flex().child(
                    Button::new("Set up pm for machines")
                        .enabled(self.model.busy.is_none())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.model.set_up_plugin();
                            cx.notify();
                        })),
                ),
            );
        Some(Frame::card(cx).child(body).into_any_element())
    }
}
