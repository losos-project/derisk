//! The wizard's questions about what kind of app, in what language, what it
//! does, and the prompt that comes of it.

use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div, px};
use mcsapi_components_gpui::{
    Alert, AlertVariant, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, RadioGroup,
    Switch, Textarea, Tokens,
};

use super::{SetupField, SetupState};
use crate::window::{Agent, nav::Nav};
use derisk_agent_core::questions::Language;

impl Agent {
    fn setup_state(&self) -> Option<&SetupState> {
        self.setup.as_ref()
    }

    /// A switch bound to one of the wizard's yes-or-no answers.
    fn kind_option(
        cx: &mut Context<Self>,
        label: &'static str,
        on: bool,
        set: fn(&mut derisk_agent_core::questions::AppSetup, bool),
    ) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .flex()
                    .child(Switch::new(label, on).label(label).on_change(cx.listener(
                        move |this, &value: &bool, _, cx| {
                            this.edit_setup(cx, |form| set(&mut form.setup, value));
                        },
                    ))),
            )
            .into_any_element()
    }

    pub(super) fn kind_step(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(state) = self.setup_state() else {
            return div().into_any_element();
        };
        let setup = &state.form.setup;
        let options = [
            Self::kind_option(cx, t!("A Flatpak"), setup.flatpak, |setup, on| {
                setup.flatpak = on;
            }),
            Self::kind_option(cx, t!("A WASM app"), setup.wasm, |setup, on| {
                setup.wasm = on;
            }),
            Self::kind_option(
                cx,
                t!("A derisk palette plugin"),
                setup.picked.palette,
                |setup, on| setup.picked.palette = on,
            ),
            Self::kind_option(
                cx,
                t!("A derisk overview widget"),
                setup.picked.widget,
                |setup, on| setup.picked.widget = on,
            ),
        ];
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(Nav::title(cx, t!("What kind of app is it?")))
            .children(options)
            .into_any_element()
    }

    pub(super) fn language_step(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(state) = self.setup_state() else {
            return div().into_any_element();
        };
        let language = state.form.setup.language;
        // One group per row: a single group centres each row's contents.
        let radio =
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .children(Language::ALL.iter().copied().map(|option| {
                    let chosen = if option == language { 0 } else { usize::MAX };
                    div().flex().child(
                        RadioGroup::new(("language", option as usize), [option.label()], chosen)
                            .on_change(cx.listener(move |this, _: &usize, _, cx| {
                                this.edit_setup(cx, |form| form.setup.set_language(option));
                            })),
                    )
                }));
        let verdict = language.limits().map(|limits| {
            Alert::new(t!(
                "%{name} is not the recommended choice",
                name = language.name()
            ))
            .variant(AlertVariant::Default)
            .description(limits)
        });
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(Nav::title(
                cx,
                t!("Which language should the agent write it in?"),
            ))
            .child(radio)
            .children(verdict)
            .into_any_element()
    }

    pub(super) fn description_step(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(state) = self.setup_state() else {
            return div().into_any_element();
        };
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(Nav::title(cx, t!("What should the app do?")))
            .child(Textarea::new(state.fields.input(SetupField::Description)).rows(10))
            .into_any_element()
    }

    pub(super) fn prompt_step(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(state) = self.setup_state() else {
            return div().into_any_element();
        };
        let edited = state.form.prompt_edited;
        let _ = Tokens::get(cx);
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(Nav::title(cx, t!("The prompt")))
                    .children(
                        edited.then(|| Badge::new(t!("Edited")).variant(BadgeVariant::Secondary)),
                    )
                    .child(div().flex_1())
                    .children(edited.then(|| {
                        Button::new(t!("Rebuild from answers"))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.edit_setup(cx, |form| {
                                    form.prompt = form.setup.prompt();
                                    form.prompt_edited = false;
                                });
                            }))
                    })),
            )
            .child(Textarea::new(state.fields.input(SetupField::Prompt)).rows(22))
            .into_any_element()
    }
}
