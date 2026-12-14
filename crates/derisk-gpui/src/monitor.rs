//! The System Monitor as a GPUI view.
//!
//! Sampling, sorting and ending processes come from `derisk-monitor`; this
//! draws them in the shared frame.

use std::time::Duration;

use derisk_monitor::{
    HISTORY, MonitorApp, SortKey, View, proc::format_duration, proc::format_kib, terminate,
};
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, PathBuilder,
    Render, StatefulInteractiveElement, Styled, Subscription, Window, canvas, div, point,
    prelude::*, px,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, TextInput, Tokens};

use crate::frame::{self, Page};

/// The System Monitor window's root view.
pub struct Monitor {
    app: MonitorApp,
    filter: gpui::Entity<TextInput>,
    _filter: Subscription,
}

impl Monitor {
    /// A monitor sampling `/proc` every second.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut app = MonitorApp::default();
        app.refresh();
        let filter = cx.new(|cx| TextInput::new(cx).placeholder("Name or PID"));
        let subscription = cx.observe(&filter, |this: &mut Self, input, cx| {
            this.app.filter = input.read(cx).text().to_owned();
            cx.notify();
        });
        window.set_window_title("System Monitor");
        let interval = app.interval;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(interval).await;
                if this
                    .update(cx, |this, cx| {
                        this.app.refresh();
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        Self {
            app,
            filter,
            _filter: subscription,
        }
    }

    fn sort_header(&self, cx: &mut Context<Self>, narrow: bool) -> AnyElement {
        let t = Tokens::get(cx);
        let mut row = div()
            .flex()
            .items_center()
            .h(px(34.0))
            .px(px(8.0))
            .border_b_1()
            .border_color(t.border)
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM);
        for (name, key, column) in COLUMNS {
            if narrow && !column.phone {
                continue;
            }
            let mark = match (key, self.app.sort) {
                (Some(key), sort) if key == sort => {
                    if matches!(sort, SortKey::Pid | SortKey::Name) {
                        "▲ "
                    } else {
                        "▼ "
                    }
                }
                _ => "",
            };
            let cell = column.apply(div().id(name)).child(format!("{mark}{name}"));
            row = row.child(match key {
                Some(key) => cell
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.app.sort = key;
                        cx.notify();
                    }))
                    .into_any_element(),
                None => cell.into_any_element(),
            });
        }
        row.into_any_element()
    }

    fn table(&self, narrow: bool, cx: &mut Context<Self>) -> AnyElement {
        let rows = self.app.rows();
        if rows.is_empty() {
            return frame::empty(cx, "No processes match", "Try another name or PID.")
                .into_any_element();
        }
        let mut list = div()
            .id("processes")
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_y_scroll();
        for p in rows {
            let pid = p.pid;
            let selected = self.app.selected == Some(pid);
            let texts = [
                p.pid.to_string(),
                p.name.clone(),
                state(p.state).to_owned(),
                format!("{:.1}%", p.cpu),
                format_kib(p.rss),
                p.threads.to_string(),
            ];
            let mut row = frame::list_row(cx, ("process", pid as usize), selected)
                .px(px(8.0))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.app.selected = Some(pid);
                    cx.notify();
                }));
            for ((_, _, column), text) in COLUMNS.iter().zip(texts) {
                if narrow && !column.phone {
                    continue;
                }
                row = row.child(column.apply(div()).child(text));
            }
            list = list.child(row);
        }
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(self.sort_header(cx, narrow))
            .child(list)
            .into_any_element()
    }

    fn confirmation(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pid = self.app.confirm?;
        let t = Tokens::get(cx);
        let name = self
            .app
            .snapshot
            .processes
            .iter()
            .find(|p| p.pid == pid)
            .map_or_else(|| format!("process {pid}"), |p| p.name.clone());
        let body = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(16.0))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(format!("End {name}?")),
            )
            .child(frame::note(
                cx,
                "It is asked to close, so it can save its work first. Anything unsaved \
                 that it does not save is lost.",
            ))
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(
                        Button::new("Confirm end")
                            .variant(ButtonVariant::Destructive)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let name = this
                                    .app
                                    .snapshot
                                    .processes
                                    .iter()
                                    .find(|p| p.pid == pid)
                                    .map_or_else(|| format!("process {pid}"), |p| p.name.clone());
                                this.app.status = Some(match terminate(pid) {
                                    Ok(()) => Ok(format!("Asked {name} to end")),
                                    Err(error) => Err(format!("Could not end {name}: {error}")),
                                });
                                this.app.confirm = None;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("Cancel")
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.app.confirm = None;
                                cx.notify();
                            })),
                    ),
            );
        Some(frame::striped_card(cx, t.destructive, body).into_any_element())
    }

    fn processes(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let count = self.app.rows().len();
        let description = format!(
            "{count} of {} · CPU {:.0}%",
            self.app.snapshot.processes.len(),
            self.app.snapshot.cpu
        );
        let filter = div()
            .w(px(if phone { 280.0 } else { 220.0 }))
            .child(Input::new(&self.filter));
        let content = div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(frame::header(
                cx,
                phone,
                "Processes",
                description,
                vec![filter.into_any_element()],
            ))
            .children(self.confirmation(cx))
            .child(
                frame::card(cx)
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(self.table(phone || false, cx)),
            );
        Page::new().wide().show(phone, content).into_any_element()
    }

    fn resources(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let s = &self.app.snapshot;
        let t = Tokens::get(cx);
        let history: Vec<f32> = self.app.history().iter().copied().collect();
        let graph = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                window.paint_quad(gpui::fill(bounds, t.background).corner_radii(t.radius));
                let mid = bounds.origin.y + bounds.size.height / 2.0;
                let mut rule = PathBuilder::stroke(px(1.0));
                rule.move_to(point(bounds.origin.x, mid));
                rule.line_to(point(bounds.origin.x + bounds.size.width, mid));
                if let Ok(path) = rule.build() {
                    window.paint_path(path, t.border);
                }
                if history.len() < 2 {
                    return;
                }
                let step = bounds.size.width / (HISTORY - 1) as f32;
                let offset = HISTORY - history.len();
                let mut line = PathBuilder::stroke(px(2.0));
                for (i, cpu) in history.iter().enumerate() {
                    let at = point(
                        bounds.origin.x + step * (offset + i) as f32,
                        bounds.origin.y
                            + bounds.size.height * (1.0 - cpu.clamp(0.0, 100.0) / 100.0),
                    );
                    if i == 0 {
                        line.move_to(at);
                    } else {
                        line.line_to(at);
                    }
                }
                if let Ok(path) = line.build() {
                    window.paint_path(path, t.primary);
                }
            },
        )
        .w_full()
        .h(px(120.0));
        let meter = |label: &str, used: u64, total: u64| {
            let fraction = if total == 0 {
                0.0
            } else {
                used as f32 / total as f32
            };
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .child(
                            div()
                                .flex_1()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(label.to_owned()),
                        )
                        .child(frame::note(
                            cx,
                            if total == 0 {
                                "None".to_owned()
                            } else {
                                format!("{} of {}", format_kib(used), format_kib(total))
                            },
                        )),
                )
                .child(frame::meter(cx, fraction))
        };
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
        let content = div()
            .id("resources")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(frame::header(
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
            .child(frame::subheading(cx, "Processor"))
            .child(
                frame::card(cx)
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
                            .child(frame::note(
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
            .child(frame::subheading(cx, "Memory"))
            .child(
                frame::card(cx)
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(meter("Memory", m.used(), m.total))
                    .child(meter("Swap", m.swap_used(), m.swap_total)),
            )
            .child(frame::subheading(cx, "Load"))
            .child(
                frame::card(cx)
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .children(load_rows)
                    .child(frame::note(
                        cx,
                        "How many processes, on average, were running or waiting for a core.",
                    )),
            );
        Page::new().show(phone, content).into_any_element()
    }

    fn action_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let selected = self
            .app
            .selected
            .and_then(|pid| self.app.snapshot.processes.iter().find(|p| p.pid == pid));
        let mut buttons = Vec::new();
        if self.app.status.is_some() {
            buttons.push(
                Button::new("Dismiss")
                    .variant(ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.app.status = None;
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        // Ending is the process list's, so Resources leaves it out.
        if self.app.view == View::Processes {
            buttons.push(
                Button::new("End process")
                    .variant(ButtonVariant::Destructive)
                    .enabled(selected.is_some() && self.app.confirm.is_none())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.app.confirm = this.app.selected;
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        let status = match (&self.app.status, selected) {
            (Some(Ok(done)), _) => div().child(done.clone()),
            (Some(Err(error)), _) => div().text_color(t.destructive).child(error.clone()),
            (None, Some(p)) => div().child(format!(
                "{} · {:.1}% CPU · {}",
                p.name,
                p.cpu,
                format_kib(p.rss)
            )),
            (None, None) => {
                let m = &self.app.snapshot.memory;
                frame::note(
                    cx,
                    format!(
                        "CPU {:.0}% · Memory {} of {}",
                        self.app.snapshot.cpu,
                        format_kib(m.used()),
                        format_kib(m.total)
                    ),
                )
            }
        };
        frame::action_bar(cx, vec![status.into_any_element()], buttons).into_any_element()
    }
}

/// A process's one-letter state in words, as `ps` documents the letters.
fn state(letter: char) -> &'static str {
    match letter {
        'R' => "Running",
        'S' => "Sleeping",
        'D' => "Waiting",
        'Z' => "Zombie",
        'T' | 't' => "Stopped",
        'I' => "Idle",
        'X' => "Dead",
        _ => "Unknown",
    }
}

/// How a process table column is laid out: its width, whether it takes what
/// is left, and whether a phone keeps it.
#[derive(Clone, Copy)]
struct Column {
    width: f32,
    grow: bool,
    phone: bool,
}

impl Column {
    fn apply<E: Styled>(&self, cell: E) -> E {
        let cell = cell
            .px(px(8.0))
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis();
        if self.grow {
            cell.flex_1().min_w_0()
        } else {
            cell.w(px(self.width)).flex_none()
        }
    }
}

/// Process table columns, with what each sorts by, if anything.
const COLUMNS: [(&str, Option<SortKey>, Column); 6] = [
    (
        "PID",
        Some(SortKey::Pid),
        Column {
            width: 64.0,
            grow: false,
            phone: true,
        },
    ),
    (
        "Name",
        Some(SortKey::Name),
        Column {
            width: 0.0,
            grow: true,
            phone: true,
        },
    ),
    (
        "State",
        None,
        Column {
            width: 84.0,
            grow: false,
            phone: false,
        },
    ),
    (
        "CPU",
        Some(SortKey::Cpu),
        Column {
            width: 72.0,
            grow: false,
            phone: true,
        },
    ),
    (
        "Memory",
        Some(SortKey::Memory),
        Column {
            width: 92.0,
            grow: false,
            phone: true,
        },
    ),
    (
        "Threads",
        None,
        Column {
            width: 72.0,
            grow: false,
            phone: false,
        },
    ),
];

impl Render for Monitor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = frame::is_phone(window);
        let entries = [
            (View::Processes, "Processes"),
            (View::Resources, "Resources"),
        ]
        .into_iter()
        .map(|(view, label)| {
            frame::nav_entry(cx, label, label, self.app.view == view)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.app.view = view;
                    cx.notify();
                }))
                .into_any_element()
        })
        .collect();
        let navigation = frame::navigation(cx, phone, "System Monitor", entries);
        let page = match self.app.view {
            View::Processes => self.processes(phone, cx),
            View::Resources => self.resources(phone, cx),
        };
        let body = if phone {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(navigation)
                .child(page)
        } else {
            div().size_full().flex().child(navigation).child(page)
        };
        frame::root(cx)
            .child(div().flex_1().min_h_0().child(body))
            .child(self.action_bar(cx))
    }
}

/// How often a sample is taken: the monitor's own default.
pub const REFRESH: Duration = Duration::from_secs(1);
