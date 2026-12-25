//! The Android, Windows and macOS apps as one GPUI view.
//!
//! The system's state, its apps and the orders to it come from
//! `derisk-guests`; this draws them in the shared frame.

mod pages;
mod render;
mod setup;

use derisk_guests::{Guest, GuestModel, Page};
use gpui::{AppContext as _, Context, Entity, Subscription, Window};
use mcsapi_components_gpui::TextInput;

/// The window's root view.
pub struct GuestView {
    model: GuestModel,
    search: Entity<TextInput>,
    _search: Subscription,
}

impl GuestView {
    /// `guest`'s app, on the Apps page when `apps`.
    pub fn new(guest: Guest, apps: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut model = GuestModel::new(guest);
        if apps {
            model.page = Page::Apps;
        }
        let search = cx.new(|cx| TextInput::new(cx).placeholder("Search apps"));
        let subscription = cx.observe(&search, |this: &mut Self, input, cx| {
            input.read(cx).text().clone_into(&mut this.model.search);
            cx.notify();
        });
        window.set_window_title(guest.name());
        cx.spawn(async move |this, cx| {
            loop {
                let wait = this.update(cx, |this, cx| {
                    this.model.receive();
                    cx.notify();
                    this.model.refresh_after()
                });
                let Ok(wait) = wait else { break };
                cx.background_executor().timer(wait).await;
            }
        })
        .detach();
        Self {
            model,
            search,
            _search: subscription,
        }
    }
}
