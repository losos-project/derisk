//! The package step's parts for Flatpak and WASM apps.

use derisk_words::t;
use gpui::{AnyElement, App, Context, Div, IntoElement, ParentElement, Styled as _, div};
use mcsapi_components_gpui::{Input, Measure, Select, Switch};

use super::SetupField;
use crate::window::{Agent, nav::Nav};
use derisk_agent_core::questions::{FlatpakRuntime, PwaDisplay};

impl Agent {
    pub(super) fn flatpak_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(state) = &self.setup else {
            return Vec::new();
        };
        let metadata = &state.form.setup.metadata;
        let selected = FlatpakRuntime::ALL
            .iter()
            .position(|runtime| *runtime == metadata.flatpak_runtime);
        let runtime = Select::new(
            "flatpak-runtime",
            FlatpakRuntime::ALL.iter().map(|runtime| runtime.id()),
            selected,
        )
        .width(240.0)
        .on_change(cx.listener(|this, index: &Option<usize>, _, cx| {
            if let Some(runtime) = index
                .and_then(|index| FlatpakRuntime::ALL.get(index))
                .copied()
            {
                this.edit_setup(cx, |form| {
                    form.setup.metadata.flatpak_runtime = runtime;
                    form.setup.metadata.flatpak_runtime_version = runtime.default_version().into();
                });
            }
        }));
        let permission =
            |cx: &mut Context<Self>,
             label: &'static str,
             on: bool,
             set: fn(&mut derisk_agent_core::questions::Metadata, bool)| {
                div()
                    .flex()
                    .child(Switch::new(label, on).label(label).on_change(cx.listener(
                        move |this, value: &bool, _, cx| {
                            let value = *value;
                            this.edit_setup(cx, |form| set(&mut form.setup.metadata, value));
                        },
                    )))
            };
        let permissions = div()
            .flex()
            .flex_col()
            .gap(Measure::space(6.0))
            .child(permission(
                cx,
                "GPU",
                metadata.flatpak_devices.gpu,
                |m, on| {
                    m.flatpak_devices.gpu = on;
                },
            ))
            .child(permission(
                cx,
                t!("Network"),
                metadata.flatpak_reach.network,
                |m, on| {
                    m.flatpak_reach.network = on;
                },
            ))
            .child(permission(
                cx,
                t!("Home folder"),
                metadata.flatpak_reach.home,
                |m, on| {
                    m.flatpak_reach.home = on;
                },
            ))
            .child(permission(
                cx,
                t!("Audio"),
                metadata.flatpak_devices.audio,
                |m, on| {
                    m.flatpak_devices.audio = on;
                },
            ));
        vec![
            Nav::subtitle(cx, t!("Flatpak")).into_any_element(),
            self.text_row(cx, t!("App ID"), SetupField::FlatpakId, 320.0),
            Self::labelled(
                cx,
                t!("Runtime"),
                div()
                    .flex()
                    .flex_wrap()
                    .gap(Measure::space(8.0))
                    .child(runtime)
                    .child(self.field_only(SetupField::RuntimeVersion, 80.0)),
            ),
            Self::labelled(cx, t!("Permissions"), permissions),
        ]
    }

    pub(super) fn field_only(&self, field: SetupField, width: f32) -> AnyElement {
        match &self.setup {
            Some(state) => Input::new(state.fields.input(field))
                .width(width)
                .into_any_element(),
            None => div().into_any_element(),
        }
    }

    /// A colour's field with its name in front, which stay together.
    fn colour(&self, cx: &App, name: &'static str, field: SetupField) -> Div {
        div()
            .flex()
            .items_center()
            .gap(Measure::space(8.0))
            .child(Nav::small_note(cx, name))
            .child(self.field_only(field, 90.0))
    }

    pub(super) fn wasm_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(state) = &self.setup else {
            return Vec::new();
        };
        let metadata = &state.form.setup.metadata;
        let mut rows = vec![Self::labelled(
            cx,
            t!("Web app"),
            Switch::new("pwa", metadata.pwa)
                .label(t!("Also a PWA, with a web app manifest"))
                .on_change(cx.listener(|this, value: &bool, _, cx| {
                    let value = *value;
                    this.edit_setup(cx, |form| form.setup.metadata.pwa = value);
                })),
        )];
        if !metadata.pwa {
            return rows;
        }
        let selected = PwaDisplay::ALL
            .iter()
            .position(|display| *display == metadata.pwa_display);
        let display = Select::new(
            "pwa-display",
            PwaDisplay::ALL.iter().map(|display| display.value()),
            selected,
        )
        .width(200.0)
        .on_change(cx.listener(|this, index: &Option<usize>, _, cx| {
            if let Some(display) = index.and_then(|index| PwaDisplay::ALL.get(index)).copied() {
                this.edit_setup(cx, |form| form.setup.metadata.pwa_display = display);
            }
        }));
        rows.push(self.text_row(cx, t!("Short name"), SetupField::PwaShortName, 200.0));
        rows.push(self.text_row(cx, t!("Start URL"), SetupField::PwaStartUrl, 200.0));
        rows.push(Self::labelled(cx, t!("Display"), display));
        rows.push(Self::labelled(
            cx,
            t!("Colours"),
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(Measure::space(8.0))
                .child(self.colour(cx, "theme", SetupField::PwaThemeColor))
                .child(self.colour(cx, "background", SetupField::PwaBackgroundColor)),
        ));
        rows
    }
}
