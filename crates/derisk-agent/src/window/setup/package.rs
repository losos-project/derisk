//! The wizard's package step: the metadata every format shares, and what
//! each chosen format adds.

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div, px};
use mcsapi_components_gpui::Input;

use super::SetupField;
use crate::window::{Agent, nav::Nav};

impl Agent {
    /// A labelled row of the package step.
    pub(super) fn labelled(
        cx: &Context<Self>,
        label: &'static str,
        content: impl IntoElement,
    ) -> AnyElement {
        div()
            .flex()
            .items_start()
            .gap(px(8.0))
            .child(
                div()
                    .w(px(120.0))
                    .flex_none()
                    .child(Nav::small_note(cx, label)),
            )
            .child(div().flex_1().min_w_0().child(content))
            .into_any_element()
    }

    pub(super) fn text_row(
        &self,
        cx: &Context<Self>,
        label: &'static str,
        field: SetupField,
        width: f32,
    ) -> AnyElement {
        let Some(state) = &self.setup else {
            return div().into_any_element();
        };
        Self::labelled(
            cx,
            label,
            div()
                .w_full()
                .max_w(px(width))
                .child(Input::new(state.fields.input(field))),
        )
    }

    pub(super) fn package_step(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(state) = &self.setup else {
            return div().into_any_element();
        };
        let setup = &state.form.setup;
        let mut rows = vec![
            Nav::title(cx, "Package metadata").into_any_element(),
            Nav::note(
                cx,
                "Shared by every package below; the agent copies it into each format.",
            )
            .into_any_element(),
            self.text_row(cx, "Package name", SetupField::Name, 320.0),
            self.text_row(cx, "Display name", SetupField::DisplayName, 320.0),
            self.text_row(cx, "Summary", SetupField::Summary, 480.0),
            self.text_row(cx, "Version", SetupField::Version, 120.0),
            self.text_row(cx, "Licence", SetupField::License, 240.0),
            self.text_row(cx, "Homepage", SetupField::Homepage, 480.0),
            self.text_row(cx, "Folder", SetupField::Folder, 480.0),
        ];
        if setup.losos {
            rows.push(Nav::subtitle(cx, "pm").into_any_element());
            rows.push(self.text_row(cx, "Dependencies", SetupField::PmDependencies, 480.0));
        }
        if setup.flatpak {
            rows.extend(self.flatpak_rows(cx));
        }
        if setup.wasm {
            rows.push(Nav::subtitle(cx, "WASM").into_any_element());
            rows.extend(self.wasm_rows(cx));
        }
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .children(rows)
            .into_any_element()
    }
}
