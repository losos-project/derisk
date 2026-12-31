//! What is under way, along the bottom.

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonVariant, Spinner, Tokens};

use super::Compatibility;
use derisk_gpui_kit::frame::Frame;

impl Compatibility {
    /// What the page shown, a machine's or a system's, is doing in words.
    pub(super) fn action_bar(&self, machine: bool, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let mut status: Vec<AnyElement> = Vec::new();
        let mut buttons = Vec::new();
        let page = self.systems.shown().filter(|_| !machine);
        let (busy, said) = match page {
            Some(page) => (&page.busy, &page.said),
            None => (&self.machines.busy, &self.machines.status),
        };
        if let Some(busy) = busy {
            status.push(Spinner::new().into_any_element());
            status.push(div().child(busy.clone()).into_any_element());
        } else if let Some(said) = said {
            let line = match said {
                Ok(done) => div().child(done.clone()),
                Err(error) => div().text_color(t.destructive).child(error.clone()),
            };
            status.push(line.into_any_element());
            let dismiss = Button::new("Dismiss")
                .variant(ButtonVariant::Ghost)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if machine {
                        this.machines.status = None;
                    } else if let Some(page) = this.systems.shown_mut() {
                        page.said = None;
                    }
                    cx.notify();
                }));
            buttons.push(dismiss.into_any_element());
        } else if let Some(page) = page {
            status.push(Frame::note(cx, page.count_text()).into_any_element());
        }
        Frame::action_bar(cx, status, buttons).into_any_element()
    }
}
