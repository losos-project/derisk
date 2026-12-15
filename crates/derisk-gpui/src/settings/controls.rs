//! What a settings row holds: a control that edits one field of the
//! settings through a function, so a row says which field and nothing else.

use std::ops::RangeInclusive;

use derisk_settings::Settings as Model;
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, SharedString, Styled, div, px};
use mcsapi_components_gpui::{Checkbox, Select, Slider, ToggleGroup};

use super::SettingsWindow;
use crate::frame::Frame;

/// A slider's range, step and how its value reads beside it.
pub(super) struct Dial {
    id: &'static str,
    value: f32,
    range: RangeInclusive<f32>,
    step: f32,
    suffix: &'static str,
    zero: Option<&'static str>,
}

impl Dial {
    /// A dial at `value` between `min` and `max`, in whole steps.
    pub(super) fn new(id: &'static str, value: f32, min: f32, max: f32) -> Self {
        Self {
            id,
            value,
            range: min..=max,
            step: 1.0,
            suffix: "",
            zero: None,
        }
    }

    pub(super) fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// The unit written after the value.
    pub(super) fn suffix(mut self, suffix: &'static str) -> Self {
        self.suffix = suffix;
        self
    }

    /// What zero is called instead of "0".
    pub(super) fn zero(mut self, word: &'static str) -> Self {
        self.zero = Some(word);
        self
    }

    /// The value as the row writes it.
    fn text(&self) -> String {
        match self.zero {
            Some(word) if self.value.round() == 0.0 => word.to_owned(),
            _ => format!("{}{}", (self.value * 100.0).round() / 100.0, self.suffix),
        }
    }

    /// A slider's value as the whole number a setting stores.
    pub(super) fn whole<T: TryFrom<u32> + Default>(value: f32) -> T {
        T::try_from(value.round().max(0.0) as u32).unwrap_or_default()
    }
}

impl SettingsWindow {
    /// A row of `rows`' controls in a card, each as [`Self::row`] draws it.
    pub(super) fn rows(rows: Vec<Div>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(18.0))
            .children(rows)
            .into_any_element()
    }

    /// `label` in the column on the left, then `control`.
    pub(super) fn row(&self, label: impl Into<SharedString>, control: impl IntoElement) -> Div {
        let (width, gap) = if self.phone {
            (110.0, 16.0)
        } else {
            (200.0, 40.0)
        };
        div()
            .flex()
            .items_start()
            .gap(px(gap))
            .child(
                div()
                    .w(px(width))
                    .flex_none()
                    .pt(px(6.0))
                    .child(label.into()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(control),
            )
    }

    /// A line of explanation under a row, in the control column.
    pub(super) fn note_row(&self, cx: &gpui::App, text: &'static str) -> Div {
        self.row("", Frame::note(cx, text).w_full())
    }

    /// A checkbox that sets a flag.
    pub(super) fn check(
        cx: &mut Context<Self>,
        id: &'static str,
        text: &'static str,
        on: bool,
        apply: fn(&mut Model, bool),
    ) -> Checkbox {
        Checkbox::new(id, on).label(text).on_change(cx.listener(
            move |this, value: &bool, _, cx| {
                apply(&mut this.app.settings, *value);
                cx.notify();
            },
        ))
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
        let text = dial.text();
        let slider = Slider::new(dial.id, dial.value, dial.range)
            .step(dial.step)
            .width(width)
            .on_change(cx.listener(move |this, value: &f32, _, cx| {
                apply(&mut this.app.settings, *value);
                cx.notify();
            }));
        div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(slider)
            .child(div().min_w(px(64.0)).child(text))
    }
}
