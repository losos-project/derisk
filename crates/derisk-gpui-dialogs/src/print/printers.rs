//! The printers a document can go to, and how the one that is picked prints.

use derisk_dialogs::Printout;
use derisk_system_settings::printers::{destination::Destination, option::Setting};
use gpui::{AppContext as _, Context};

use super::Print;

/// Where the document goes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Target {
    /// Nowhere yet: no printer has been found.
    #[default]
    Nowhere,
    /// To the printer at this place in the list.
    Printer(usize),
    /// To a PDF file.
    File,
}

/// What is known of the printers so far.
#[derive(Debug, Default)]
pub(super) struct Printers {
    found: Vec<Destination>,
    target: Target,
    /// Whether the network may still have others.
    looked: bool,
    /// What the picked printer lets a person choose, once it has said so.
    settings: Option<Vec<Setting>>,
}

impl Printers {
    pub(super) const fn found(&self) -> &[Destination] {
        self.found.as_slice()
    }

    pub(super) const fn chosen(&self) -> Target {
        self.target
    }

    /// Whether the network may still have others.
    pub(super) const fn looking(&self) -> bool {
        !self.looked
    }

    /// Whether the picked printer has yet to say what it can do.
    pub(super) const fn waiting(&self) -> bool {
        matches!(self.target, Target::Printer(_)) && self.settings.is_none()
    }

    pub(super) fn settings(&self) -> &[Setting] {
        self.settings.as_deref().unwrap_or_default()
    }

    fn printer(&self) -> Option<&Destination> {
        match self.target {
            Target::Printer(index) => self.found.get(index),
            Target::Nowhere | Target::File => None,
        }
    }

    /// Where the document goes, if anywhere.
    pub(super) fn target(&self) -> Option<Printout> {
        if self.target == Target::File {
            return Some(Printout::to(None));
        }
        Some(Printout::to(Some(self.printer()?.queue().to_owned())))
    }

    /// How the printer is to print, as CUPS says it.
    pub(super) fn options(&self) -> Vec<(String, String)> {
        let options = self.settings().iter().filter_map(|setting| {
            let value = setting.choices().get(setting.chosen()?)?.value();
            Some((setting.keyword().to_owned(), value.to_owned()))
        });
        options.collect()
    }
}

impl Print {
    /// Looks for printers: the computer's own first, which takes no time.
    pub(super) fn look(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let (here, default) = cx.background_spawn(async { Destination::here() }).await;
            let known = here.clone();
            let shown = this.update(cx, |this, cx| {
                this.offer(here, default.as_deref(), cx);
            });
            if shown.is_err() {
                return;
            }
            let others = cx.background_spawn(async move { Destination::nearby(&known) });
            let others = others.await;
            this.update(cx, |this, cx| {
                this.printers.looked = true;
                this.offer(others, None, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Adds `found` to the printers. Until one is picked it is the one that
    /// was used the last time, or the queue `default`, or any.
    pub fn offer(
        &mut self,
        found: Vec<Destination>,
        default: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        self.printers.found.extend(found);
        if self.printers.target == Target::Nowhere {
            let place = |queue: &str| {
                let mut found = self.printers.found.iter();
                found.position(|found| found.queue() == queue)
            };
            let usual = place(self.printing.queue()).or_else(|| default.and_then(place));
            let any = (!self.printers.found.is_empty()).then_some(0);
            if let Some(index) = usual.or(any) {
                self.pick(Target::Printer(index), cx);
            }
        }
        cx.notify();
    }

    /// Prints to `target`, and asks it what it can do.
    pub(super) fn pick(&mut self, target: Target, cx: &mut Context<Self>) {
        self.printers.target = target;
        self.printers.settings = None;
        cx.notify();
        let Some(printer) = self.printers.printer().cloned() else {
            return;
        };
        let asked = printer.clone();
        let settings = cx.background_spawn(async move { asked.settings() });
        cx.spawn(async move |this, cx| {
            let settings = settings.await;
            this.update(cx, |this, cx| {
                // Another one may have been picked meanwhile.
                if this.printers.printer() == Some(&printer) {
                    this.say(settings, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// The printer that is picked can do this.
    pub fn say(&mut self, settings: Vec<Setting>, cx: &mut Context<Self>) {
        self.printers.settings = Some(settings);
        cx.notify();
    }

    /// Sets the printer's setting at `index` to its choice `chosen`.
    pub(super) fn set(&mut self, index: usize, chosen: usize, cx: &mut Context<Self>) {
        let settings = self.printers.settings.as_mut();
        if let Some(setting) = settings.and_then(|settings| settings.get_mut(index)) {
            setting.choose(chosen);
        }
        cx.notify();
    }
}
