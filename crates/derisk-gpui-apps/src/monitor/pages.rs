//! The Processes page and its End process question.

use derisk_monitor::{proc::format_kib, terminate};
use gpui::{
    AnyElement, Context, Div, FontWeight, IntoElement, ParentElement, Styled, Window, div, px,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, Tokens};

use super::Monitor;
use derisk_gpui_kit::frame::{Frame, Page};

impl Monitor {
    pub(super) fn confirmation(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pid = self.app.confirm?;
        let t = Tokens::get(cx);
        let name = self.app.name_of(pid);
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
                                let name = this.app.name_of(pid);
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
        let shown = format!(
            "{count} of {} · CPU {:.0}%",
            self.app.snapshot.processes.len(),
            self.app.snapshot.cpu
        );
        let [selected, done] = self.selection();
        let description = Frame::facts([shown, selected, done]);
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
            .children(self.failure(cx))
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

    /// What is selected, and what the last End process did.
    fn selection(&self) -> [String; 2] {
        let selected = self.app.selected_process().map(|process| {
            let note = process.owner.note().unwrap_or_default().to_owned();
            let (cpu, memory) = (process.cpu, format_kib(process.rss));
            Frame::facts([process.name.clone(), format!("{cpu:.1}% CPU"), memory, note])
        });
        let done = self.app.status.clone().and_then(Result::ok);
        [selected.unwrap_or_default(), done.unwrap_or_default()]
    }

    /// Why the last End process failed, until it is dismissed.
    fn failure(&self, cx: &mut Context<Self>) -> Option<Div> {
        let why = self.app.status.as_ref()?.as_ref().err()?;
        let dismiss = Button::new("Dismiss")
            .variant(ButtonVariant::Ghost)
            .on_click(cx.listener(|this, _, _, cx| {
                this.app.status = None;
                cx.notify();
            }));
        Some(Frame::failed(
            cx,
            why.clone(),
            vec![dismiss.into_any_element()],
        ))
    }
}
