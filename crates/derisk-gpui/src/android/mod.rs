//! The Android app as a GPUI view.
//!
//! The Pixel's state, its apps and the orders to it come from
//! `derisk-android`; this draws them in the shared frame.

mod pages;
mod render;

use derisk_android::{AndroidModel, Page};
use gpui::{AppContext as _, Context, Entity, Subscription, Window};
use mcsapi_components_gpui::TextInput;

/// The Android window's root view.
pub struct Android {
    model: AndroidModel,
    search: Entity<TextInput>,
    _search: Subscription,
}

impl Android {
    /// The Android app, on the Apps page when `apps`.
    pub fn new(apps: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut model = AndroidModel::new();
        if apps {
            model.page = Page::Apps;
        }
        let search = cx.new(|cx| TextInput::new(cx).placeholder("Search apps"));
        let subscription = cx.observe(&search, |this: &mut Self, input, cx| {
            input.read(cx).text().clone_into(&mut this.model.search);
            cx.notify();
        });
        window.set_window_title("Android");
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
