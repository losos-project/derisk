//! The project setup wizard: five steps of questions about the app a new
//! project builds, then the prompt they add up to. The answers and the
//! prompt are [`derisk_agent_core::questions`]'s.

mod fields;
mod formats;
mod package;
mod steps;

use derisk_gpui_kit::frame::Frame;
use derisk_words::{Words, t};
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, ScrollArea, Tokens};

use super::{Agent, CenterView, Page};
use derisk_agent_core::questions::{AppSetup, STEPS, SetupForm};

pub(super) use fields::{SetupField, SetupFields};

/// The wizard while it is open.
pub(super) struct SetupState {
    pub form: SetupForm,
    pub fields: SetupFields,
}

impl Agent {
    /// Opens the wizard on `setup`, for a new project or for `project_id`.
    pub(super) fn open_setup(
        &mut self,
        setup: AppSetup,
        project_id: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let form = SetupForm::new(setup, project_id);
        let fields = SetupFields::new(&form, cx);
        self.setup = Some(SetupState { form, fields });
        self.page = Page::Setup;
        self.view = CenterView::Chat;
        self.pane = super::Pane::Center;
        cx.notify();
    }

    /// Changes the wizard's answers, and the fields to match.
    pub(super) fn edit_setup(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut SetupForm)) {
        if let Some(state) = &mut self.setup {
            edit(&mut state.form);
            state.fields.sync(&state.form, cx);
        }
        cx.notify();
    }

    /// The wizard as the middle of the window.
    pub(super) fn setup_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(state) = &self.setup else {
            self.page = Page::NewChat;
            return div().into_any_element();
        };
        let t = Tokens::get(cx);
        let form = &state.form;
        let title = if form.project_id.is_some() {
            t!("Set up the project's app")
        } else {
            t!("New project")
        };
        let problem = form.setup.problem(form.step.min(STEPS.len() - 2));
        let step = match form.step {
            0 => self.kind_step(cx),
            1 => self.language_step(cx),
            2 => self.package_step(cx),
            3 => self.description_step(cx),
            _ => self.prompt_step(cx),
        };
        let step_scroll = ScrollArea::down("setup-scroll")
            .bar_outside(Frame::BESIDE)
            .child(step);
        div()
            .size_full()
            .max_w(px(720.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(super::nav::Nav::heading(cx, title))
                    .child(
                        Button::new(t!("Cancel"))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.setup = None;
                                this.page = Page::NewChat;
                                cx.notify();
                            })),
                    ),
            )
            .child(self.stepper(cx))
            .child(step_scroll)
            .children(problem.map(|problem| {
                div()
                    .text_size(px(13.0))
                    .text_color(t.destructive)
                    .child(problem)
            }))
            .child(self.step_buttons(cx))
            .into_any_element()
    }

    fn stepper(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(state) = &self.setup else {
            return div().into_any_element();
        };
        let (current, reachable) = (state.form.step, state.form.reachable());
        let t = Tokens::get(cx);
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(4.0))
            .children(STEPS.iter().enumerate().flat_map(|(index, title)| {
                let variant = match index.cmp(&current) {
                    std::cmp::Ordering::Equal => ButtonVariant::Default,
                    std::cmp::Ordering::Less => ButtonVariant::Secondary,
                    std::cmp::Ordering::Greater => ButtonVariant::Ghost,
                };
                let button = Button::new(format!("{} {}", index + 1, Words::of(title)))
                    .variant(variant)
                    .size(ButtonSize::Sm)
                    .enabled(index <= reachable)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.edit_setup(cx, |form| form.go_to(index));
                    }))
                    .into_any_element();
                let arrow = (index + 1 < STEPS.len()).then(|| {
                    div()
                        .text_color(t.muted_foreground)
                        .child("›")
                        .into_any_element()
                });
                std::iter::once(button).chain(arrow)
            }))
            .into_any_element()
    }

    fn step_buttons(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(state) = &self.setup else {
            return div().into_any_element();
        };
        let form = &state.form;
        let step = form.step;
        let problem = form.setup.problem(step.min(STEPS.len() - 2)).is_some();
        let can_start = !problem && !form.prompt.trim().is_empty();
        let last = step + 1 >= STEPS.len();
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(div().children((step > 0).then(|| {
                Button::new(t!("Back"))
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.edit_setup(cx, |form| form.go_to(step - 1));
                    }))
            })))
            .child(if last {
                Button::new(t!("Create project and start"))
                    .enabled(can_start)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(state) = this.setup.take() {
                            this.finish_setup(state, cx);
                        }
                        cx.notify();
                    }))
            } else {
                Button::new(t!("Next"))
                    .enabled(!problem)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.edit_setup(cx, |form| form.go_to(step + 1));
                    }))
            })
            .into_any_element()
    }
}
