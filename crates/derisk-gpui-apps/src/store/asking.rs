//! Which stores a search asks besides the lists on this computer, and how
//! they are reached. A store learns the words only when the person chose it.

use derisk_store::{Answer, Source};
use derisk_words::t;
use gpui::{Action, AnyElement, Context, IntoElement, MenuItem, ParentElement, Styled, div};
use mcsapi_components_gpui::{Measure, Spinner, Tokens};

use super::Store;
use derisk_gpui_kit::frame::Frame;

/// Has searches ask a store too, or no longer.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = store, no_json)]
pub(super) struct AskToo(Source);

/// Reaches the stores through Tor, or no longer.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = store, no_json)]
pub(super) struct ThroughTor(bool);

impl Store {
    /// The stores to search too and how to reach them, for the menu. There
    /// are none on a computer that has flatpak's remotes alone.
    pub(super) fn search_items(&self) -> Vec<MenuItem> {
        let sources = self.model.askable().map(|source| {
            let item = MenuItem::action(
                t!("Also search %{name}", name = source.name()),
                AskToo(source),
            );
            item.checked(self.model.asks(source))
        });
        let mut items: Vec<_> = sources.collect();
        if let Some(on) = self.model.tor().filter(|_| !items.is_empty()) {
            let tor = MenuItem::action(t!("Through Tor"), ThroughTor(!on)).checked(on);
            items.push(MenuItem::separator());
            items.push(tor.disabled(!self.model.idle()));
        }
        items
    }

    pub(super) fn ask_too(&mut self, AskToo(source): &AskToo, cx: &mut Context<Self>) {
        let on = self.model.asks(*source);
        self.model.ask_too(*source, !on);
        cx.notify();
    }

    pub(super) fn through_tor(&mut self, ThroughTor(on): &ThroughTor, cx: &mut Context<Self>) {
        self.model.set_tor(*on);
        cx.notify();
    }

    /// Which stores have still to answer, and what the others refused with.
    pub(super) fn asking(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let asked = self.model.askable();
        let asked: Vec<Source> = asked.filter(|&source| self.model.asks(source)).collect();
        let red = Tokens::get(cx).destructive;
        let said = asked.into_iter().filter_map(|source| {
            let name = source.name();
            match self.model.answer(source) {
                Answer::Waiting => {
                    let row = div()
                        .flex()
                        .items_center()
                        .gap(Measure::space(8.0))
                        .child(Spinner::new());
                    Some(row.child(Frame::note(cx, t!("Asking %{name}", name))))
                }
                Answer::Failed(why) => Some(div().text_color(red).child(why.to_owned())),
                Answer::Here => None,
            }
        });
        let said: Vec<_> = said.collect();
        (!said.is_empty()).then(|| Frame::group().children(said).into_any_element())
    }
}
