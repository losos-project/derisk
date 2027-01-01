//! The Resources page: CPU history, memory, swap and load.

use derisk_monitor::proc::format_duration;
use derisk_words::t;
use gpui::{AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::Measure;

use super::{
    Monitor,
    graph::{CpuGraph, Meter},
};
use derisk_gpui_kit::frame::{Frame, Page};

impl Monitor {
    pub(super) fn resources(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let s = &self.app.snapshot;
        let history: Vec<f32> = self.app.sampler.history.iter().copied().collect();
        let graph = CpuGraph::new(history, cx).element();
        let m = &s.memory;
        // The kernel's averages are over these many minutes.
        let load_rows = [1, 5, 15].into_iter().zip(s.load).map(|(minutes, load)| {
            div()
                .flex()
                .child(div().flex_1().child(t!("%{minutes} min", minutes)))
                .child(div().child(format!("{load:.2}")))
        });
        let meters = [
            Meter::new(t!("In use"), m.used(), m.total).element(cx),
            Meter::new(t!("Swap"), m.swap_used(), m.swap_total).element(cx),
        ];
        let content = Frame::column("resources")
            .child(Frame::state(
                cx,
                phone,
                t!("Up %{uptime}", uptime = format_duration(s.uptime)),
                Vec::new(),
            ))
            .child(Frame::subheading(cx, t!("Processor")))
            .child(
                Frame::group()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(Measure::space(8.0))
                            .child(
                                div()
                                    .text_size(Measure::text(22.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(format!("{:.0}%", s.cpu)),
                            )
                            .child(Frame::note(
                                cx,
                                match s.cpus {
                                    1 => t!("busy across 1 core, over the last minute").to_owned(),
                                    count => t!(
                                        "busy across %{count} cores, over the last minute",
                                        count
                                    ),
                                },
                            )),
                    )
                    .child(graph),
            )
            .child(Frame::subheading(cx, t!("Memory")))
            .child(Frame::group().gap(Measure::space(14.0)).children(meters))
            .child(Frame::subheading(cx, t!("Load")))
            .child(Frame::group().children(load_rows));
        Page::new().show(phone, content).into_any_element()
    }
}
