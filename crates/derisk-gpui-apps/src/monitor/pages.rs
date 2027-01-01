//! The Processes page and its End process question.

use derisk_monitor::{proc::format_kib, terminate};
use derisk_words::t;
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Window, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Dialog, Input};

use super::Monitor;
use derisk_gpui_kit::{
    Question,
    frame::{Frame, Page},
};

impl Monitor {
    /// The question before End process.
    pub(super) fn confirmation(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Dialog> {
        let pid = self.app.confirm?;
        let title = t!("End %{pid}?", pid = self.app.name_of(pid));
        let loss = t!(
            "It is asked to close, so it can save its work first. Anything unsaved that \
                    it does not save is lost."
        );
        let yes = move |this: &mut Self, _: &mut Context<Self>| {
            let name = this.app.name_of(pid);
            this.app.status = Some(match terminate(pid) {
                Ok(()) => Ok(t!("Asked %{name} to end", name)),
                Err(error) => Err(t!("Could not end %{name}: %{error}", name, error)),
            });
            this.app.confirm = None;
        };
        let no = |this: &mut Self, _: &mut Context<Self>| this.app.confirm = None;
        Some(Question::new(title, loss, t!("End process")).dialog(window, cx, yes, no))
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
        let shown = t!(
            "%{count} of %{total} · CPU %{cpu}%",
            count,
            total = self.app.snapshot.processes.len(),
            cpu = format_args!("{:.0}", self.app.snapshot.cpu)
        );
        let [selected, done] = self.selection();
        let description = Frame::facts([shown, selected, done]);
        let content = Frame::column("processes-page")
            .child(Frame::header(
                cx,
                phone,
                t!("Processes"),
                description,
                Vec::new(),
            ))
            .child(Input::new(&self.filter))
            .children(self.failure(cx))
            .child(Frame::list(self.table(narrow, cx)));
        Page::new().wide().show(phone, content).into_any_element()
    }

    /// What is selected, and what the last End process did.
    fn selection(&self) -> [String; 2] {
        let selected = self.app.selected_process().map(|process| {
            let note = process.owner.note().unwrap_or_default().to_owned();
            let (cpu, memory) = (process.cpu, format_kib(process.rss));
            Frame::facts([
                process.name.clone(),
                t!("%{cpu}% CPU", cpu = format_args!("{cpu:.1}")),
                memory,
                note,
            ])
        });
        let done = self.app.status.clone().and_then(Result::ok);
        [selected.unwrap_or_default(), done.unwrap_or_default()]
    }

    /// Why the last End process failed, until it is dismissed.
    fn failure(&self, cx: &mut Context<Self>) -> Option<Div> {
        let why = self.app.status.as_ref()?.as_ref().err()?;
        let dismiss = Button::new(t!("Dismiss"))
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
