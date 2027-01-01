//! The Printers page: the printers this computer prints to, how each one
//! prints and what waits for it.

use derisk_system_settings::printers::{
    Printer, change::Change, condition::Activity, option::Setting, queue::Job, snapshot::Snapshot,
};
use derisk_words::t;
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, SharedString, Styled, div};
use mcsapi_components_gpui::{
    Button, ButtonSize, ButtonVariant, Collapsible, Measure, Select, Spinner,
};

use crate::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn printers(&mut self, cx: &mut Context<Self>) -> AnyElement {
        self.printers.poll();
        let Some(snapshot) = self.printers.snapshot().cloned() else {
            return Spinner::new().into_any_element();
        };
        if !snapshot.running() {
            self.idle();
            let line = t!("Printing is turned off on this computer.");
            return div().child(line).into_any_element();
        }
        let mut parts = Vec::new();
        if let Some(label) = self.printers.busy() {
            parts.push(self.working(&label, cx).into_any_element());
        } else {
            self.idle();
            if let Some(status) = self.printers.status() {
                parts.push(Self::failure(cx, status.to_owned()).into_any_element());
            }
        }
        for printer in snapshot.printers() {
            parts.push(self.printer(printer, &snapshot, cx));
        }
        parts.push(self.more_printers(cx));
        Self::section(parts)
            .gap(Measure::space(28.0))
            .into_any_element()
    }

    /// A printer's name and how it is, what waits for it, and how it prints
    /// when it is open.
    fn printer(
        &self,
        printer: &Printer,
        snapshot: &Snapshot,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let default = snapshot.default_queue() == Some(printer.queue());
        let open = self.printers.is_open(printer);
        let mut line = vec![printer.condition().to_string()];
        line.extend((!printer.place().is_empty()).then(|| printer.place().to_owned()));
        line.extend(default.then(|| t!("Used by default").to_owned()));
        let target = printer.clone();
        let name = printer.name().to_owned();
        let head = div()
            .py(Measure::space(4.0))
            .child(Self::heading(name.clone()))
            .child(line.join(" · "));
        let mut inside = Vec::new();
        if open {
            let settings = printer.settings().iter();
            let rows = settings.map(|setting| self.setting(printer, setting, cx));
            let rows: Vec<Div> = rows.collect();
            if !rows.is_empty() {
                inside.push(Self::rows(rows));
            }
            inside.push(self.printer_actions(printer, default, cx));
        }
        let about = Collapsible::new(format!("printer-{}", printer.queue()), name)
            .header(head)
            .held(
                open,
                cx.listener(move |this, _, _, cx| {
                    this.printers.toggle(&target);
                    cx.notify();
                }),
            )
            .child(Self::section(inside).gap(Measure::space(16.0)));
        let waiting = snapshot
            .jobs()
            .iter()
            .filter(|job| job.is_for(printer.queue()));
        let mut parts = vec![about.into_any_element()];
        parts.extend(waiting.map(|job| self.waiting(job, cx)));
        Self::section(parts).into_any_element()
    }

    /// A document that waits, which opens to the button that takes it out.
    fn waiting(&self, job: &Job, cx: &mut Context<Self>) -> AnyElement {
        let title = match job.known() {
            Some(known) if job.mine() => known.title().to_owned(),
            Some(known) => format!("{} · {}", known.title(), known.owner()),
            None => t!("Somebody else's document").to_owned(),
        };
        if job.known().is_none() {
            let line = div().px(Measure::space(8.0)).truncate().child(title);
            return line.into_any_element();
        }
        let id = format!("cancel-{}", job.id());
        let cancel = self.change(id, t!("Cancel"), Change::Cancel(job.clone()), cx);
        Frame::actions(format!("job-{}", job.id()), title, [cancel]).into_any_element()
    }

    /// A list of what `setting` can be.
    fn setting(&self, printer: &Printer, setting: &Setting, cx: &mut Context<Self>) -> Div {
        let id = format!("{}-{}", printer.queue(), setting.keyword());
        let labels = setting
            .choices()
            .iter()
            .map(|choice| choice.label().to_owned());
        let (queue, of) = (printer.queue().to_owned(), setting.clone());
        let select = Select::new(SharedString::from(id), labels, setting.chosen())
            .label(setting.label().to_owned())
            .width(self.room.fit(260.0))
            .enabled(self.printers.busy().is_none())
            .on_change(cx.listener(move |this, pick: &Option<usize>, _, cx| {
                if let Some(pick) = *pick {
                    let change = Change::Choose(queue.clone(), of.clone(), pick);
                    this.printers.make(change);
                }
                cx.notify();
            }));
        self.row(setting.label().to_owned(), select)
    }

    /// What can be done with an open printer.
    fn printer_actions(
        &self,
        printer: &Printer,
        default: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let stopped = printer.condition().activity() == Activity::Stopped;
        let offers = [
            (stopped, t!("Resume"), Change::Resume(printer.clone())),
            (true, t!("Print a test page"), Change::Test(printer.clone())),
            (
                !default,
                t!("Use by default"),
                Change::UseByDefault(printer.clone()),
            ),
        ];
        let mut row = div().flex().flex_wrap().gap(Measure::space(8.0));
        for (_, label, change) in offers.into_iter().filter(|(offered, ..)| *offered) {
            let id = format!("{label}-{}", printer.queue());
            row = row.child(self.change(id, label, change, cx));
        }
        // LosOS adds it again for as long as it is plugged in.
        if !printer.plugged_in() {
            let target = printer.clone();
            row = row.child(
                Button::new(t!("Remove"))
                    .id(format!("remove-{}", printer.queue()))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .enabled(self.printers.busy().is_none())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.printers.leave(Some(target.clone()));
                        cx.notify();
                    })),
            );
        }
        row.into_any_element()
    }

    /// A button that has `change` made.
    fn change(
        &self,
        id: String,
        label: &'static str,
        change: Change,
        cx: &mut Context<Self>,
    ) -> Button {
        Button::new(label)
            .id(id)
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .enabled(self.printers.busy().is_none())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.printers.make(change.clone());
                cx.notify();
            }))
    }
}
