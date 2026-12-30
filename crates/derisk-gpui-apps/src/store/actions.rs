//! What can be done to one app: Install, or Open, Update and Remove.

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant};

use super::Store;

impl Store {
    /// Install, or Open, Update and Remove, or the question before Remove.
    pub(super) fn actions(&mut self, id: &str, cx: &mut Context<Self>) -> AnyElement {
        let idle = self.model.idle();
        let id = id.to_owned();
        let button = |label: String, name: &str| Button::new(label).id(Self::key(&[name, &id]));
        let mut row = div().flex().flex_wrap().items_center().gap(px(8.0));
        if self.model.confirm.as_deref() == Some(id.as_str()) {
            let (remove, cancel) = (id.clone(), id.clone());
            return row
                .child(div().min_w_0().child(format!(
                    "Remove {}? Its data stays until you remove that too.",
                    self.model.name(&id)
                )))
                .child(
                    button("Remove".into(), "confirm")
                        .variant(ButtonVariant::Destructive)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.model.remove(&remove);
                            cx.notify();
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
        if let Some(installed) = self.model.installed.get(&id) {
            let removable = !installed.comes_with_the_system();
            let (open, update_id, remove) = (id.clone(), id.clone(), id.clone());
            row = row.child(
                button("Open".into(), "open")
                    .enabled(idle)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model.open(&open);
                        cx.notify();
                    })),
            );
            if self.model.updates.contains(&id) {
                row = row.child(
                    button("Update".into(), "update")
                        .variant(ButtonVariant::Outline)
                        .enabled(idle)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.model.update(Some(&update_id));
                            cx.notify();
                        })),
                );
            }
            if removable {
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
        } else if self.model.on_phone(&id) {
            let open = id.clone();
            row = row.child(
                button("Open".into(), "open")
                    .enabled(idle)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model.open(&open);
                        cx.notify();
                    })),
            );
        } else if let Some(label) = self.get_label(&id) {
            let install = id.clone();
            row = row.child(button(label, "install").enabled(idle).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.model.install(&install);
                    cx.notify();
                },
            )));
        }
        row.into_any_element()
    }
}
