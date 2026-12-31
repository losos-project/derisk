//! The Compatibility app: a page for each other system whose apps run here.
//!
//! The systems' states, their apps and the orders to them come from
//! `derisk-guests`; this draws them in the shared frame.

mod page;
mod render;
mod setup;

use derisk_guests::{Guest, Systems};
use gpui::{AppContext as _, Context, Entity, Subscription};
use mcsapi_components_gpui::TextInput;

/// The window's root view.
pub struct Compatibility {
    systems: Systems,
    search: Entity<TextInput>,
    _search: Subscription,
}

impl Compatibility {
    /// The app on `system`'s page, or on that of a system the person uses.
    pub fn new(system: Option<Guest>, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| TextInput::new(cx).placeholder("Search apps"));
        let subscription = cx.observe(&search, |this: &mut Self, input, cx| {
            let text = input.read(cx).text();
            if this.systems.shown().is_some_and(|page| page.search != text)
                && let Some(page) = this.systems.shown_mut()
            {
                text.clone_into(&mut page.search);
                cx.notify();
            }
        });
        cx.spawn(async move |this, cx| {
            loop {
                let wait = this.update(cx, |this, cx| {
                    this.systems.receive();
                    cx.notify();
                    this.systems.refresh_after()
                });
                let Ok(wait) = wait else { break };
                cx.background_executor().timer(wait).await;
            }
        })
        .detach();
        Self {
            systems: Systems::new(system),
            search,
            _search: subscription,
        }
    }

    /// Shows `system`'s page, with what its apps were searched for.
    fn choose(&mut self, system: Guest, cx: &mut Context<Self>) {
        self.systems.choose(system);
        let text = self.systems.shown().map(|page| page.search.clone());
        self.search.update(cx, |input, cx| {
            input.set_text(text.unwrap_or_default(), cx);
        });
        cx.notify();
    }
}
