//! The Compatibility app: a page for each other system whose apps run here,
//! and for each virtual machine the person made.
//!
//! The systems' states, their apps and the orders to them come from
//! `derisk-guests`, those of the machines from `derisk-machines`; this draws
//! them in the shared frame.

mod machine;
mod menus;
mod page;
mod question;
mod render;
mod setup;
mod version;

use derisk_gpui_kit::{RightClick, Sidebar, glyph::Glyphs, menus::Menus};
use derisk_guests::{Guest, Systems};
use derisk_machines::MachinesModel;
use derisk_words::t;
use gpui::{AppContext as _, Context, Entity, FocusHandle, Subscription, Window};
use mcsapi_components_gpui::TextInput;

/// The window's root view.
pub struct Compatibility {
    systems: Systems,
    glyphs: Glyphs,
    /// The machines. The one picked there has its page shown.
    machines: MachinesModel,
    search: Entity<TextInput>,
    /// The keyboard, while it is not in the search.
    focus: FocusHandle,
    right_click: RightClick,
    sidebar: Sidebar,
    _subscriptions: [Subscription; 2],
}

impl Compatibility {
    /// The app on `system`'s page, or on that of a system the person uses.
    pub fn new(system: Option<Guest>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| TextInput::new(cx).placeholder(t!("Search")));
        let focus = cx.focus_handle();
        let sidebar = Sidebar::new(&focus, cx);
        let kept = Menus::keep_keyboard(focus.clone(), window, cx);
        let searched = cx.observe(&search, |this: &mut Self, input, cx| {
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
                    this.machines.receive();
                    this.machines.look_if_stale();
                    cx.notify();
                    let machines = this.machines.refresh_after();
                    this.systems.refresh_after().min(machines)
                });
                let Ok(wait) = wait else { break };
                cx.background_executor().timer(wait).await;
            }
        })
        .detach();
        Self {
            systems: Systems::new(system),
            glyphs: Glyphs::default(),
            machines: MachinesModel::new(),
            search,
            focus,
            right_click: RightClick::default(),
            sidebar,
            _subscriptions: [searched, kept],
        }
    }

    /// Shows the page of `system`'s entry in the list.
    fn choose(&mut self, system: Guest, cx: &mut Context<Self>) {
        self.machines.selected = None;
        self.systems.choose(system);
        self.turned(cx);
    }

    /// Shows `system`'s own page, one of its entry's.
    fn pick(&mut self, system: Guest, cx: &mut Context<Self>) {
        self.systems.pick(system);
        self.turned(cx);
    }

    /// Another page is shown: with what its apps were searched for.
    fn turned(&mut self, cx: &mut Context<Self>) {
        let text = self.systems.shown().map(|page| page.search.clone());
        self.search.update(cx, |input, cx| {
            input.set_text(text.unwrap_or_default(), cx);
        });
        cx.notify();
    }
}
