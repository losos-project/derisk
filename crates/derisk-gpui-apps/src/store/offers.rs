//! What the store shows of an app of another system beyond what a remote's
//! have: which stores it is in, and what is left to do when an order failed.

use derisk_store::{App, Next, Page, Source, Way};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Measure};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    /// The system an app is for, unless its page is open and says it, and
    /// its price, for its tile.
    pub(super) fn from(&self, app: &App) -> Option<String> {
        let offer = app.offer()?;
        let system = offer.source.platform();
        let is_told = self.model.platform() == Some(system);
        let system = if is_told { "" } else { system.name() };
        let from = Frame::facts([system.to_owned(), offer.price.clone()]);
        (!from.is_empty()).then_some(from)
    }

    /// The stores to take an app from, on its page, when there are several.
    pub(super) fn choices(&self, id: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let choices = self.model.choices(id);
        if choices.len() < 2 {
            return None;
        }
        let buttons = choices.into_iter().map(|(source, other)| {
            Button::new(source.name())
                .id(Self::key(&["from", source.key()]))
                .size(ButtonSize::Sm)
                .variant(if other == id {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Outline
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    // In place of this one, rather than stacking up Back.
                    this.model.page = Page::App(other.clone());
                    this.screen = 0;
                    cx.notify();
                }))
        });
        let row = div().flex().flex_wrap().gap(Measure::space(6.0));
        Some(row.children(buttons.collect::<Vec<_>>()).into_any_element())
    }

    /// What the button that gets app `id` says, or `None` when nothing here
    /// can get it.
    pub(super) fn get_label(&self, id: &str) -> Option<String> {
        let source = self.model.apps().get(id).and_then(App::source);
        match source.map(|source| (source, source.way())) {
            Some((source, Way::Page)) => {
                Some(t!("Open in %{source}", source = Self::own_store(source)))
            }
            Some((_, Way::Show)) => None,
            Some((_, Way::Install)) | None => Some(t!("Install").to_owned()),
        }
    }

    /// What `source` is called in the system it is part of.
    fn own_store(source: Source) -> &'static str {
        match source {
            Source::IphoneStore | Source::IpadStore => t!("App Store"),
            source => source.name(),
        }
    }

    /// The button for what is left to do about the last order.
    pub(super) fn next(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let label = match self.model.next.as_ref()? {
            Next::SetUp(platform) => t!("Set up %{name}", name = platform.name()),
            Next::OwnStore(source, _) => t!("Open in %{source}", source = Self::own_store(*source)),
        };
        let button = Button::new(label)
            .id("next-step")
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.go_on();
                cx.notify();
            }));
        Some(button.into_any_element())
    }
}
