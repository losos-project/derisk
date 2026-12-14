//! The Resources page: CPU history, memory, swap and load.

use derisk_monitor::proc::format_duration;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled, div, px,
};

use super::{
    Monitor,
    graph::{CpuGraph, Meter},
};
use crate::frame::{Frame, Page};

impl Monitor {
    pub(super) fn resources(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let s = &self.app.snapshot;
        let history: Vec<f32> = self.app.sampler.history.iter().copied().collect();
        let graph = CpuGraph::new(history, cx).element();
        let m = &s.memory;
        let load_rows = ["Last minute", "Last 5 minutes", "Last 15 minutes"]
            .into_iter()
            .zip(s.load)
            .map(|(label, load)| {
                div()
                    .flex()
                    .child(div().flex_1().child(label))
                    .child(div().child(format!("{load:.2}")))
            });
        let meters = [
            Meter::new("Memory", m.used(), m.total).element(cx),
            Meter::new("Swap", m.swap_used(), m.swap_total).element(cx),
        ];
        let content = div()
            .id("resources")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(Frame::header(
                cx,
                phone,
                "Resources",
                format!(
                    "Up {} · {} processes",
                    format_duration(s.uptime),
                    s.processes.len()
                ),
                Vec::new(),
            ))
            .child(Frame::subheading(cx, "Processor"))
            .child(
                Frame::card(cx)
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(px(22.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(format!("{:.0}%", s.cpu)),
                            )
                            .child(Frame::note(
                                cx,
                                format!(
                                    "busy across {} {}, over the last minute",
                                    s.cpus,
                                    if s.cpus == 1 { "core" } else { "cores" }
                                ),
                            )),
                    )
                    .child(graph),
            )
            .child(Frame::subheading(cx, "Memory"))
            .child(
                Frame::card(cx)
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .children(meters),
            )
            .child(Frame::subheading(cx, "Load"))
            .child(
                Frame::card(cx)
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .children(load_rows)
                    .child(Frame::note(
                        cx,
                        "How many processes, on average, were running or waiting for a core.",
                    )),
            );
        Page::new().show(phone, content).into_any_element()
    }
}
