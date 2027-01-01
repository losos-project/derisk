//! What can be done to one app: Install, or Open, Update and Remove.

use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div};
use mcsapi_components_gpui::{Button, ButtonVariant, Dialog, Measure};

use super::Store;
use derisk_gpui_kit::{Question, frame::Frame};

/// Something done to an app, by its button or the menu.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Deed {
    Install,
    Open,
    Update,
    /// Asks first.
    Remove,
}

impl Deed {
    /// Tells the button from those of the other apps on the page.
    const fn key(self) -> &'static str {
        match self {
            Self::Install => "install",
            Self::Open => "open",
            Self::Update => "update",
            Self::Remove => "remove",
        }
    }
}

impl Store {
    /// What can be done to app `id`, in words, the main thing first.
    pub(super) fn deeds(&self, id: &str) -> Vec<(String, Deed)> {
        let model = &self.model;
        let open = (t!("Open").to_owned(), Deed::Open);
        if let Some(installed) = model.installed.get(id) {
            let update = model.updates.iter().any(|waiting| waiting == id);
            let remove = !installed.comes_with_the_system();
            let mut deeds = vec![open];
            deeds.extend(update.then(|| (t!("Update").to_owned(), Deed::Update)));
            deeds.extend(remove.then(|| (t!("Remove").to_owned(), Deed::Remove)));
            return deeds;
        }
        if model.on_phone(id) {
            return vec![open];
        }
        let install = self.get_label(id).map(|label| (label, Deed::Install));
        install.into_iter().collect()
    }

    /// Does `deed` to app `id`.
    pub(super) fn carry_out(&mut self, deed: Deed, id: &str, cx: &mut Context<Self>) {
        match deed {
            Deed::Install => self.model.install(id),
            Deed::Open => self.model.open(id),
            Deed::Update => self.model.update(Some(id)),
            Deed::Remove => self.model.confirm = Some(id.to_owned()),
        }
        cx.notify();
    }

    /// Install or Open, and folded under it, Update and Remove.
    pub(super) fn actions(&self, id: &str, cx: &mut Context<Self>) -> AnyElement {
        let idle = self.model.idle();
        let buttons = self.deeds(id).into_iter().map(|(label, deed)| {
            let app = id.to_owned();
            let variant = match deed {
                Deed::Install | Deed::Open => ButtonVariant::Default,
                Deed::Update | Deed::Remove => ButtonVariant::Outline,
            };
            Button::new(label)
                .id(Self::key(&[deed.key(), id]))
                .variant(variant)
                .enabled(idle)
                .on_click(cx.listener(move |this, _, _, cx| this.carry_out(deed, &app, cx)))
        });
        let mut main: Vec<_> = buttons.collect();
        let rest = main.split_off(main.len().min(1));
        let more =
            (!rest.is_empty()).then(|| Frame::actions(Self::key(&["more", id]), t!("More"), rest));
        div()
            .flex()
            .flex_col()
            .gap(Measure::space(4.0))
            .child(div().flex().children(main))
            .children(more)
            .into_any_element()
    }

    /// The question before Remove.
    pub(super) fn removal(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<Dialog> {
        let app = self.model.confirm.clone()?;
        let title = t!("Remove %{name}?", name = self.model.name(&app));
        let loss = t!("Its data stays until you remove that too.");
        let yes = move |this: &mut Self, _: &mut Context<Self>| this.model.remove(&app);
        let no = |this: &mut Self, _: &mut Context<Self>| this.model.confirm = None;
        Some(Question::new(title, loss, t!("Remove")).dialog(window, cx, yes, no))
    }
}
