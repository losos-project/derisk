//! The Processes page and its End process question, and the action bar.

use derisk_monitor::{View, proc::format_kib, terminate};
use gpui::{AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled, Window, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, Tokens};

use super::Monitor;
use derisk_gpui_kit::frame::{Frame, Page};

impl Monitor {
    pub(super) fn confirmation(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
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
            .child(Frame::note(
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
        Some(Frame::striped_card(cx, t.destructive, body).into_any_element())
    }

    pub(super) fn processes(
        &self,
        phone: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // Beside the sidebar every column fits only from here on.
        let narrow = window.viewport_size().width < px(800.0);
        let count = self.app.rows().len();
        let description = format!(
            "{count} of {} · CPU {:.0}%",
            self.app.snapshot.processes.len(),
            self.app.snapshot.cpu
        );
        let filter = div()
            .w(px(if phone { 280.0 } else { 220.0 }))
            .child(Input::new(&self.filter));
        let content = Frame::column("processes-page")
            .child(Frame::header(
                cx,
                phone,
                "Processes",
                description,
                vec![filter.into_any_element()],
            ))
            .children(self.confirmation(cx))
            .child(Frame::list(
                Frame::card(cx)
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(self.table(narrow, cx)),
            ));
        Page::new().wide().show(phone, content).into_any_element()
    }

    pub(super) fn action_bar(&self, cx: &mut Context<Self>) -> AnyElement {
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
                    .enabled(
                        selected.is_some_and(|p| p.owner.note().is_none())
                            && self.app.confirm.is_none(),
                    )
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
                "{} · {:.1}% CPU · {}{}",
                p.name,
                p.cpu,
                format_kib(p.rss),
                p.owner
                    .note()
                    .map(|note| format!(" · {note}"))
                    .unwrap_or_default()
            )),
            (None, None) => {
                let m = &self.app.snapshot.memory;
                Frame::note(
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
        Frame::action_bar(cx, vec![status.into_any_element()], buttons).into_any_element()
    }
}
