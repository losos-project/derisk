//! What a settings row holds: a control that edits one field of the
//! settings through a function, so a row says which field and nothing else.

use derisk_settings_model::Settings as Model;
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, SharedString, Styled, div, px};
use mcsapi_components_gpui::{Measure, Select, Switch, ToggleGroup};

use super::{SettingsWindow, dial::Dial};
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    /// What a slider's value takes beside it, with the gap between them.
    const READ: f32 = 76.0;

    /// A row of `rows`' controls in a card, each as [`Self::row`] draws it.
    pub(super) fn rows(rows: Vec<Div>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(Measure::space(18.0))
            .children(rows)
            .into_any_element()
    }

    /// `label` in the column on the left, and `control` at the page's right
    /// edge. What takes the whole width starts beside the label.
    pub(super) fn row(&self, label: impl Into<SharedString>, control: impl IntoElement) -> Div {
        div()
            .flex()
            .items_start()
            .gap(px(self.room.gap))
            .child(
                div()
                    .w(px(self.room.label))
                    .flex_none()
                    .pt(Measure::space(6.0))
                    .child(label.into()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    // A control of one line is level with the label.
                    .min_h(Measure::control(32.0))
                    .flex()
                    .flex_col()
                    .items_end()
                    .justify_center()
                    .child(control),
            )
    }

    /// A line of explanation under a row, in the control column.
    pub(super) fn note_row(&self, cx: &gpui::App, text: &'static str) -> Div {
        self.row("", Frame::note(cx, text).w_full())
    }

    /// A switch that sets a flag.
    pub(super) fn check(
        cx: &mut Context<Self>,
        id: &'static str,
        text: &'static str,
        on: bool,
        apply: fn(&mut Model, bool),
    ) -> Switch {
        Switch::new(id, on)
            .label(text)
            .on_change(cx.listener(move |this, value: &bool, _, cx| {
                apply(&mut this.app.settings, *value);
                cx.notify();
            }))
    }

    /// A switch with a line to itself, as wide as it is and no wider.
    pub(super) fn line(switch: Switch) -> Div {
        div().flex().child(switch)
    }

    /// Segments of which one is chosen.
    pub(super) fn choose<T: Copy + PartialEq + 'static>(
        cx: &mut Context<Self>,
        id: &'static str,
        options: &[(T, impl AsRef<str>)],
        current: T,
        apply: fn(&mut Model, T),
    ) -> ToggleGroup {
        let values: Vec<T> = options.iter().map(|(value, _)| *value).collect();
        let selected = values.iter().position(|value| *value == current);
        ToggleGroup::new(
            id,
            options.iter().map(|(_, label)| label.as_ref().to_owned()),
            selected,
        )
        .on_select(cx.listener(move |this, pick: &Option<usize>, _, cx| {
            // Pressing the chosen segment again leaves it chosen.
            if let Some(value) = pick.and_then(|index| values.get(index)) {
                apply(&mut this.app.settings, *value);
            }
            cx.notify();
        }))
    }

    /// A list of which one is chosen.
    pub(super) fn pick<T: Copy + PartialEq + 'static>(
        cx: &mut Context<Self>,
        id: &'static str,
        options: &[(T, impl AsRef<str>)],
        current: T,
        apply: fn(&mut Model, T),
    ) -> Select {
        let values: Vec<T> = options.iter().map(|(value, _)| *value).collect();
        let selected = values.iter().position(|value| *value == current);
        Select::new(
            id,
            options.iter().map(|(_, label)| label.as_ref().to_owned()),
            selected,
        )
        .on_change(cx.listener(move |this, pick: &Option<usize>, _, cx| {
            if let Some(value) = pick.and_then(|index| values.get(index)) {
                apply(&mut this.app.settings, *value);
            }
            cx.notify();
        }))
    }

    /// A slider with its value written beside it.
    pub(super) fn dial(
        &self,
        cx: &mut Context<Self>,
        dial: Dial,
        apply: fn(&mut Model, f32),
    ) -> Div {
        let width = if self.phone { 140.0 } else { 260.0 };
        let width = self.room.fit(width + Self::READ) - Self::READ;
        let (slider, text) = dial.into_parts(width);
        let slider = slider.on_change(cx.listener(move |this, value: &f32, _, cx| {
            apply(&mut this.app.settings, *value);
            cx.notify();
        }));
        div()
            .flex()
            .items_center()
            .gap(Measure::space(12.0))
            .child(slider)
            .child(div().min_w(px(64.0)).text_right().child(text))
    }
}
