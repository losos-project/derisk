//! What can be done to one app: Install, or Open, Update and Remove.

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant};

use super::Store;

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
        let open = ("Open".to_owned(), Deed::Open);
        if let Some(installed) = model.installed.get(id) {
            let update = model.updates.iter().any(|waiting| waiting == id);
            let remove = !installed.comes_with_the_system();
            let mut deeds = vec![open];
            deeds.extend(update.then(|| ("Update".to_owned(), Deed::Update)));
            deeds.extend(remove.then(|| ("Remove".to_owned(), Deed::Remove)));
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

    /// Install, or Open, Update and Remove, or the question before Remove.
    pub(super) fn actions(&self, id: &str, cx: &mut Context<Self>) -> AnyElement {
        let idle = self.model.idle();
        let row = div().flex().flex_wrap().items_center().gap(px(8.0));
        if self.model.confirm.as_deref() == Some(id) {
            return row
                .child(div().min_w_0().child(format!(
                    "Remove {}? Its data stays until you remove that too.",
                    self.model.name(id)
                )))
                .children(Self::answers(id, cx))
                .into_any_element();
        }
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
        row.children(buttons.collect::<Vec<_>>()).into_any_element()
    }

    /// The answers to whether to remove app `id`.
    fn answers(id: &str, cx: &mut Context<Self>) -> [Button; 2] {
        let app = id.to_owned();
        let remove = Button::new("Remove")
            .id(Self::key(&["confirm", id]))
            .variant(ButtonVariant::Destructive)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.model.remove(&app);
                cx.notify();
            }));
        let cancel = Button::new("Cancel")
            .id(Self::key(&["cancel", id]))
            .variant(ButtonVariant::Outline)
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.confirm = None;
                cx.notify();
            }));
        [remove, cancel]
    }
}
