//! What can be done to one app: Install, or Open, Update and Remove.

use derisk_store::{App, StoreModel, flatpak::Installed};
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant};

use super::Store;

impl Store {
    /// Runs `act` on app `id` of the catalogue.
    fn with_app(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        act: impl FnOnce(&mut StoreModel, &App),
    ) {
        if let Some(catalog) = self.model.catalog.clone()
            && let Some(app) = catalog.get(id)
        {
            act(&mut self.model, app);
        }
        cx.notify();
    }

    /// Install, or Open, Update and Remove, or the question before Remove.
    pub(super) fn actions(
        &mut self,
        app: &App,
        installed: Option<&Installed>,
        update: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let idle = self.model.idle();
        let id = app.id().to_owned();
        let button = |label: String, name: &str| Button::new(label).id(Self::key(&[name, &id]));
        let mut row = div().flex().flex_wrap().items_center().gap(px(8.0));
        if self.model.confirm.as_deref() == Some(app.id()) {
            let (remove, cancel) = (id.clone(), id.clone());
            return row
                .child(div().min_w_0().child(format!(
                    "Remove {}? Its data stays until you remove that too.",
                    app.component.name
                )))
                .child(
                    button("Remove".into(), "confirm")
                        .variant(ButtonVariant::Destructive)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let installed = this.model.installed.get(&remove).cloned();
                            this.with_app(&remove, cx, |model, app| {
                                if let Some(installed) = installed {
                                    model.remove(app, &installed);
                                }
                            });
                        })),
                )
                .child(
                    button("Cancel".into(), "cancel")
                        .variant(ButtonVariant::Outline)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.model.confirm.as_deref() == Some(cancel.as_str()) {
                                this.model.confirm = None;
                            }
                            cx.notify();
                        })),
                )
                .into_any_element();
        }
        if installed.is_none() {
            let label = match self.model.machine() {
                Some(machine) => format!("Install in {machine}"),
                None => "Install".to_owned(),
            };
            let install = id.clone();
            row = row.child(button(label, "install").enabled(idle).on_click(
                cx.listener(move |this, _, _, cx| this.with_app(&install, cx, StoreModel::install)),
            ));
        } else {
            let (open, update_id, remove) = (id.clone(), id.clone(), id.clone());
            row = row.child(button("Open".into(), "open").enabled(idle).on_click(
                cx.listener(move |this, _, _, cx| this.with_app(&open, cx, StoreModel::open)),
            ));
            if update {
                row = row.child(
                    button("Update".into(), "update")
                        .variant(ButtonVariant::Outline)
                        .enabled(idle)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.with_app(&update_id, cx, |model, app| model.update(Some(app)));
                        })),
                );
            }
            row = row.child(
                button("Remove".into(), "remove")
                    .variant(ButtonVariant::Outline)
                    .enabled(idle)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model.confirm = Some(remove.clone());
                        cx.notify();
                    })),
            );
        }
        row.into_any_element()
    }
}
