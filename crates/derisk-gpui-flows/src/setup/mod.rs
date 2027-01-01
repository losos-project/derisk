//! `derisk-gpui setup`: the first-boot setup, as pages.
//!
//! The compositor under `derisk setup` starts this as an overlay over the
//! whole output. The pages, their order and what each decides are
//! [`derisk_setup::Setup`]'s; this draws them and moves the buttons' presses
//! to it. The keyboard layout picked is sent back to the compositor, which
//! owns the seat's keymap, so the field to try it in types in that layout.

mod account;
mod keymap;
mod language;
mod lists;
mod render;
mod run;
mod story;
#[cfg(test)]
mod tests;

use derisk_words::t;
use std::time::Duration;

use derisk_scene::Flow;
use derisk_setup::{Nav, Outcome, Setup};
use gpui::{Context, Entity, Subscription, UniformListScrollHandle, Window};

pub use keymap::Keymap;
pub use run::run;

use derisk_gpui_wizard::{Field, NetworkView, Stage};

/// The setup's root view.
pub struct SetupView {
    state: Setup,
    stage: Stage,
    network: Entity<NetworkView>,
    keymap: Keymap,
    layout_try: Field,
    layout_search: Field,
    zone_search: Field,
    account: account::Fields,
    scrolls: [UniformListScrollHandle; 3],
    /// The page whose list was last brought to its current choice.
    scrolled: Option<(derisk_setup::Step, String)>,
    edits: Vec<Subscription>,
    keys: Option<Subscription>,
}

impl SetupView {
    /// How often it looks for what the commands said.
    const TICK: Duration = Duration::from_millis(120);

    /// The setup, sending layouts to `keymap`.
    pub fn new(state: Setup, keymap: Keymap, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            network: NetworkView::new(state.wifi.clone(), cx),
            state,
            stage: Stage::new(Flow::Setup),
            keymap,
            layout_try: Field::new(t!("Try it"), t!("Type something"), false, cx),
            layout_search: Field::new(t!("Search"), t!("Its name or language"), false, cx),
            zone_search: Field::new(t!("Search"), t!("City or region"), false, cx),
            account: account::Fields::new(cx),
            scrolls: Default::default(),
            scrolled: None,
            edits: Vec::new(),
            keys: None,
        };
        view.type_in_picked_layout();
        view.watch_edits(cx);
        view.watch_keys(cx);
        Self::start_ticking(window, cx);
        window.set_window_title("derisk setup");
        view
    }

    /// Has the seat type in the layout picked.
    fn type_in_picked_layout(&mut self) {
        if let Some(layout) = self.state.picked_layout() {
            self.keymap.set(&layout.code());
        }
    }

    /// Redraws on every edit of a field the page reads.
    fn watch_edits(&mut self, cx: &mut Context<Self>) {
        let fields = [
            self.layout_search.entity().clone(),
            self.zone_search.entity().clone(),
        ]
        .into_iter()
        .chain(self.account.entities());
        let watched = fields.map(|field| cx.observe(&field, |_, _, cx| cx.notify()));
        self.edits = watched.collect();
    }

    /// Looks for the commands' news now and then, and redraws for it.
    fn start_ticking(window: &Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(Self::TICK).await;
                if this
                    .update(cx, |this, cx| {
                        if let Some(applying) = &mut this.state.applying {
                            applying.poll();
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    fn press(&mut self, nav: Nav, cx: &mut Context<Self>) {
        self.account.sync(&mut self.state, cx);
        if self.state.press(nav) == Outcome::Finished {
            cx.quit();
        }
        cx.notify();
    }
}
