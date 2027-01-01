//! The CPU history line and the meters under it.

use derisk_monitor::{HISTORY, proc::format_kib};
use derisk_words::t;
use gpui::{
    AnyElement, App, Bounds, FontWeight, IntoElement, ParentElement, PathBuilder, Pixels, Point,
    Styled, Window, canvas, div, point, px,
};
use mcsapi_components_gpui::{Measure, Tokens};

use derisk_gpui_kit::frame::Frame;

/// The last [`HISTORY`] CPU samples as a line in the accent, over a faint
/// fill, with a rule at half.
#[derive(Clone, Debug)]
pub struct CpuGraph {
    history: Vec<f32>,
    tokens: Tokens,
}

impl CpuGraph {
    /// A graph of `history`, oldest first, in the theme's colours.
    #[must_use]
    pub fn new(history: Vec<f32>, cx: &App) -> Self {
        Self {
            history,
            tokens: Tokens::get(cx),
        }
    }

    /// Where sample number `index` of `count` sits across `bounds`.
    fn sample_point(bounds: Bounds<Pixels>, slot: usize, cpu: f32) -> Point<Pixels> {
        let last = u16::try_from(HISTORY - 1).unwrap_or(1);
        let step = bounds.size.width / f32::from(last);
        let slot = f32::from(u16::try_from(slot).unwrap_or(last));
        point(
            bounds.origin.x + step * slot,
            bounds.origin.y + bounds.size.height * (1.0 - cpu.clamp(0.0, 100.0) / 100.0),
        )
    }

    /// Paints the fill, the rule at half and the line.
    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        let t = self.tokens;
        window.paint_quad(gpui::fill(bounds, t.field).corner_radii(t.radius));
        let mid = bounds.origin.y + bounds.size.height / 2.0;
        let mut rule = PathBuilder::stroke(px(1.0));
        rule.move_to(point(bounds.origin.x, mid));
        rule.line_to(point(bounds.origin.x + bounds.size.width, mid));
        if let Ok(path) = rule.build() {
            window.paint_path(path, t.border);
        }
        if self.history.len() < 2 {
            return;
        }
        let offset = HISTORY - self.history.len();
        let mut line = PathBuilder::stroke(px(2.0));
        for (i, cpu) in self.history.iter().enumerate() {
            let at = Self::sample_point(bounds, offset + i, *cpu);
            if i == 0 {
                line.move_to(at);
            } else {
                line.line_to(at);
            }
        }
        if let Ok(path) = line.build() {
            window.paint_path(path, t.primary);
        }
    }

    /// The graph as an element, 120 px tall.
    #[must_use]
    pub fn element(self) -> AnyElement {
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| self.paint(bounds, window),
        )
        .w_full()
        .h(Measure::control(120.0))
        .into_any_element()
    }
}

/// How much of `total` is `used`: its label and figures over a bar.
#[derive(Clone, Copy, Debug)]
pub struct Meter {
    label: &'static str,
    used: u64,
    total: u64,
}

impl Meter {
    /// A meter for `used` of `total` KiB.
    #[must_use]
    pub const fn new(label: &'static str, used: u64, total: u64) -> Self {
        Self { label, used, total }
    }

    /// The filled share, 0 to 1, in thousandths so no float is cast.
    fn fraction(self) -> f32 {
        if self.total == 0 {
            return 0.0;
        }
        let thousandths = self.used.saturating_mul(1000) / self.total;
        f32::from(u16::try_from(thousandths.min(1000)).unwrap_or(1000)) / 1000.0
    }

    /// The meter as an element.
    #[must_use]
    pub fn element(self, cx: &App) -> AnyElement {
        let figures = if self.total == 0 {
            t!("None").to_owned()
        } else {
            t!(
                "%{used} of %{total}",
                used = format_kib(self.used),
                total = format_kib(self.total)
            )
        };
        div()
            .flex()
            .flex_col()
            .gap(Measure::space(6.0))
            .child(
                div()
                    .flex()
                    .child(
                        div()
                            .flex_1()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.label),
                    )
                    .child(Frame::note(cx, figures)),
            )
            .child(Frame::meter(cx, self.fraction()))
            .into_any_element()
    }
}
