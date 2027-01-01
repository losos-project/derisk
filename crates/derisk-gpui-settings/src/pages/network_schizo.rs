//! The Network page's schizo mode section: the switch, and each step of
//! connecting to Tor with what holds it up.

use derisk_system_settings::schizo::step::{State, Step};
use derisk_words::t;
use gpui::{AnyElement, App, Context, Div, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Measure, Spinner, Switch};

use crate::SettingsWindow;

impl SettingsWindow {
    /// Schizo mode's switch; nothing on a system without the mode.
    pub(super) fn schizo_section(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.network.poll_schizo();
        let schizo = &self.network.schizo;
        let status = schizo.status()?;
        let pending = schizo.switching();
        let on = pending.unwrap_or(status.on);
        let (line, error) = (status.describe(), schizo.error().map(str::to_owned));
        let (steps, stopped) = (schizo.steps(), schizo.stopped());
        let mut parts = vec![
            Self::heading(t!("Schizo mode")).into_any_element(),
            // In a row of its own: a column would stretch it, which centres it.
            div()
                .flex()
                .child(
                    Switch::new("schizo", on)
                        .label(t!("Send everything through Tor"))
                        .enabled(pending.is_none())
                        .on_change(cx.listener(|this, on: &bool, _, cx| {
                            this.network.schizo.switch(*on);
                            cx.notify();
                        })),
                )
                .into_any_element(),
        ];
        match pending {
            Some(false) => parts.push(
                self.working(t!("Turning schizo mode off…"), cx)
                    .into_any_element(),
            ),
            Some(true) if steps.is_empty() => parts.push(
                self.working(t!("Turning schizo mode on…"), cx)
                    .into_any_element(),
            ),
            _ => {
                parts.push(div().child(line).into_any_element());
                parts.extend(
                    steps
                        .iter()
                        .map(|step| Self::schizo_step(cx, step).into_any_element()),
                );
            }
        }
        if stopped {
            parts.push(
                div()
                    .flex()
                    .child(
                        Button::new(t!("Start again"))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.network.schizo.switch(true);
                                cx.notify();
                            })),
                    )
                    .into_any_element(),
            );
        }
        if let Some(error) = error {
            parts.push(Self::failure(cx, error).into_any_element());
        }
        Some(Self::section(parts).into_any_element())
    }

    /// One step: its mark, what it does, and under that what there is to say.
    fn schizo_step(cx: &App, step: &Step) -> Div {
        let mark = match step.state() {
            State::Running | State::HeldUp => Spinner::new().size(16.0).into_any_element(),
            State::Done => "●".into_any_element(),
            State::Failed => "✖".into_any_element(),
            State::Waiting => "○".into_any_element(),
        };
        let wrong = matches!(step.state(), State::HeldUp | State::Failed);
        let detail = step.detail().map(str::to_owned).map(|detail| {
            if wrong {
                Self::failure(cx, detail)
            } else {
                div().child(detail)
            }
        });
        div()
            .flex()
            .items_start()
            .gap(Measure::space(12.0))
            .child(
                div()
                    .w(px(16.0))
                    .h(px(23.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .child(mark),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(step.label())
                    .children(detail),
            )
    }
}
