//! A slider's range and step, and how its value reads beside it.

use derisk_nearest::Nearest;
use std::ops::RangeInclusive;

use mcsapi_components_gpui::Slider;

/// A slider's range, step and how its value reads beside it.
pub(super) struct Dial {
    id: &'static str,
    value: f32,
    range: RangeInclusive<f32>,
    step: f32,
    suffix: &'static str,
    zero: Option<&'static str>,
    shown: Option<String>,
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
            shown: None,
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

    /// Writes `text` beside the slider instead of its value, for a scale
    /// the value does not read on.
    pub(super) fn shown(mut self, text: String) -> Self {
        self.shown = Some(text);
        self
    }

    /// The value as the row writes it.
    fn text(&self) -> String {
        if let Some(text) = &self.shown {
            return text.clone();
        }
        match self.zero {
            Some(word) if self.value.round() == 0.0 => word.to_owned(),
            _ => format!("{} {}", (self.value * 100.0).round() / 100.0, self.suffix)
                .trim_end()
                .to_owned(),
        }
    }

    /// The slider, `width` pixels wide, and the text that reads beside it.
    pub(super) fn into_parts(self, width: f32) -> (Slider, String) {
        let text = self.text();
        let slider = Slider::new(self.id, self.value, self.range)
            .step(self.step)
            .width(width);
        (slider, text)
    }

    /// A slider's value as the whole number a setting stores.
    pub(super) fn whole<T: TryFrom<u32> + Default>(value: f32) -> T {
        let whole: u32 = value.round().nearest();
        T::try_from(whole).unwrap_or_default()
    }
}
