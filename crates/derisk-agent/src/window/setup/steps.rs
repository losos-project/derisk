//! The wizard's questions about what kind of app, in what language, what it
//! does, and the prompt that comes of it.

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div, px};
use mcsapi_components_gpui::{
    Alert, AlertVariant, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Checkbox,
    RadioGroup, Textarea, Tokens,
};

use super::{SetupField, SetupState};
use crate::{
    questions::Language,
    window::{Agent, nav::Nav},
};

impl Agent {
    fn setup_state(&self) -> Option<&SetupState> {
        self.setup.as_ref()
    }

    /// A checkbox bound to one of the wizard's yes-or-no answers, with the
    /// line under it saying what it means.
    fn kind_option(
        &self,
        cx: &mut Context<Self>,
        label: &'static str,
        hint: &'static str,
        on: bool,
        set: fn(&mut crate::questions::AppSetup, bool),
    ) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(Checkbox::new(label, on).label(label).on_change(cx.listener(
                move |this, value: &bool, _, cx| {
                    let value = *value;
                    this.edit_setup(cx, |form| set(&mut form.setup, value));
                },
            )))
            .child(div().pl(px(26.0)).child(Nav::small_note(cx, hint)))
            .into_any_element()
    }

    pub(super) fn kind_step(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(state) = self.setup_state() else {
            return div().into_any_element();
        };
        let setup = &state.form.setup;
        let options = [
            self.kind_option(
                cx,
                "A LosOS app",
                "The agent writes a pm recipe (build.rhai) for it.",
                setup.losos,
                |setup, on| setup.losos = on,
            ),
            self.kind_option(
                cx,
                "A Flatpak",
                "The agent writes a flatpak-builder manifest, installable from Bazaar.",
                setup.flatpak,
                |setup, on| setup.flatpak = on,
            ),
            self.kind_option(
                cx,
                "A WASM app",
                "Built for wasm32-wasip2 and run sandboxed by any WASI runtime.",
                setup.wasm,
                |setup, on| setup.wasm = on,
            ),
            self.kind_option(
                cx,
                "A derisk palette plugin",
                "Rows in the desktop's command palette; the Agent writes a starter crate.",
                setup.palette_plugin,
                |setup, on| setup.palette_plugin = on,
            ),
            self.kind_option(
                cx,
                "A derisk overview widget",
                "Cards on the desktop's overview, drawn in the theme; the Agent writes a starter crate.",
                setup.widget_plugin,
                |setup, on| setup.widget_plugin = on,
            ),
        ];
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(Nav::title(cx, "What kind of app is it?"))
            .child(Nav::note(cx, "Pick one or more."))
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
        let verdict = if language == Language::Rust {
            Nav::note(cx, language.note()).into_any_element()
        } else {
            Alert::new(format!("{} is not the recommended choice", language.name()))
                .variant(AlertVariant::Default)
                .description(format!(
                    "{} Rust gets all of that and is what the Agent's tools are built around.",
                    language.note()
                ))
                .into_any_element()
        };
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(Nav::title(
                cx,
                "Which language should the agent write it in?",
            ))
            .child(Nav::note(
                cx,
                "These are the languages mcsapi supports. Rust is strongly recommended.",
            ))
            .child(radio)
            .child(verdict)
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
            .child(Nav::title(cx, "What should the app do?"))
            .child(Nav::note(
                cx,
                "Describe it the way you would to a person: what it is for, what is on screen, what happens when you use it.",
            ))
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
                    .child(Nav::title(cx, "The prompt"))
                    .children(edited.then(|| Badge::new("Edited").variant(BadgeVariant::Secondary)))
                    .child(div().flex_1())
                    .children(edited.then(|| {
                        Button::new("Rebuild from answers")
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
            .child(Nav::note(
                cx,
                "This is what the agent gets as the project's first message. Edit it freely.",
            ))
            .child(Textarea::new(state.fields.input(SetupField::Prompt)).rows(22))
            .into_any_element()
    }
}
