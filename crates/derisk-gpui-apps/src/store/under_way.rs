//! What the store is doing, with how far it is, or why it could not.

use derisk_words::t;
use gpui::{AnyElement, Context, Div, IntoElement, Styled};
use mcsapi_components_gpui::{Button, ButtonVariant, Progress};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    /// The line under a page's header, while there is something to say.
    pub(super) fn under_way(&self, cx: &mut Context<Self>) -> Option<Div> {
        let model = &self.model;
        let Some(doing) = &model.doing else {
            let why = model.status.as_ref()?.as_ref().err()?.clone();
            let mut buttons = Vec::from_iter(self.next(cx));
            buttons.push(Self::dismiss(cx));
            return Some(Frame::failed(cx, why, buttons));
        };
        let mut more: Vec<AnyElement> = Vec::new();
        if let Some(progress) = model.progress {
            more.push(Progress::new(progress).width(160.0).into_any_element());
        }
        if !model.line.is_empty() {
            let line = Frame::note(cx, model.line.clone()).truncate();
            more.push(line.into_any_element());
        }
        let cancel = model.stoppable.then(|| {
            Button::new(t!("Cancel"))
                .id("cancel-order")
                .variant(ButtonVariant::Outline)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model.cancel();
                    cx.notify();
                }))
                .into_any_element()
        });
        let cancel = cancel.into_iter().collect();
        Some(Frame::working(doing.clone(), more, cancel))
    }

    /// What the last order did, once it is done.
    pub(super) fn done(&self) -> String {
        let done = self.model.status.clone().and_then(Result::ok);
        let done = done.filter(|_| self.model.doing.is_none());
        done.unwrap_or_default()
    }

    fn dismiss(cx: &mut Context<Self>) -> AnyElement {
        Button::new(t!("Dismiss"))
            .variant(ButtonVariant::Ghost)
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.status = None;
                cx.notify();
            }))
            .into_any_element()
    }
}
