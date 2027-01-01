//! Drawing the app: machines beside the page, under the menu.

use derisk_machines::Machine;
use derisk_words::t;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, MouseButton, ParentElement, Render,
    StatefulInteractiveElement as _, Styled, Window, div,
};

use super::{MachineView as _, Machines};
use derisk_gpui_kit::{
    RightClick,
    frame::{Frame, Page},
};

impl Render for Machines {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = Frame::is_phone(window);
        let content = if let Some(why) = self.model.unavailable.clone() {
            Frame::unavailable(
                cx,
                phone,
                t!("Machines"),
                t!("Machines are not available"),
                why,
            )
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
        let body = div().flex_1().min_h_0().child(body);
        self.root(cx)
            .child(self.menus())
            .child(RightClick::on(body, &self.focus, cx))
            .children(self.confirmation(window, cx))
            .children(self.right_click.menu())
    }
}

impl Machines {
    /// Shows the machine `name`.
    fn choose(&mut self, name: &str, cx: &mut Context<Self>) {
        self.model.selected = Some(name.to_owned());
        self.model.form = None;
        // What another machine was asked is no news of it.
        self.model.status = None;
        cx.notify();
    }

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
                let clicked = name.clone();
                self.machine_entry(machine, open, cx)
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, _, _, cx| this.choose(&clicked, cx)),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.choose(&name, cx)))
                    .into_any_element()
            })
            .collect();
        if self.model.can_create() || creating {
            let icon = self.glyphs.entry("list-add", cx);
            entries.push(
                Frame::nav_entry(cx, "new-machine", icon, t!("New machine"), creating)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.model.form.is_none() {
                            this.open_form(cx);
                        }
                    }))
                    .into_any_element(),
            );
        }
        Frame::navigation(cx, phone, Some(t!("Your machines")), entries)
    }
}
