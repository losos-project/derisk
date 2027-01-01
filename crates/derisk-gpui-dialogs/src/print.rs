//! Where a document is printed, and how.

mod draw;
mod printers;
mod row;
mod sheets;

use derisk_dialogs::{Pages, Printing, Printout};
use derisk_gpui_kit::walk::Walk;
use derisk_words::t;
use gpui::{AppContext as _, Context, Entity, FocusHandle, Subscription, Window};
use mcsapi_components_gpui::{NativeDialog, TextInput};
use mcsapi_ui::dialog::ParentWindow;

use crate::Said;
use printers::Printers;
use sheets::Sheets;

/// Which pages, as far as it is chosen in a list.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Part {
    All,
    Current,
    Selected,
    Typed,
}

/// The document, and what the person has set so far.
pub struct Print {
    printing: Printing,
    printers: Printers,
    copies: Entity<TextInput>,
    part: Part,
    /// The pages' numbers, when those are wanted.
    typed: Entity<TextInput>,
    sideways: bool,
    sheets: Sheets,
    said: Said<Printout>,
    focus: FocusHandle,
    _walk: Subscription,
    _edits: [Subscription; 2],
}

impl Print {
    /// Asks how `printing` is printed, until the person answers or closes it.
    pub(crate) fn shown(printing: Printing) -> Option<Printout> {
        let parent: ParentWindow = printing.window().parse().unwrap_or_default();
        let dialog = NativeDialog::new(t!("Print")).parent(parent);
        Said::in_window(dialog, move |said, window, cx| {
            let print = Self::new(printing, said, window, cx);
            Self::look(cx);
            print
        })
    }

    /// The view that asks and leaves the answer in `said`. It knows no
    /// printers yet.
    pub fn new(
        printing: Printing,
        said: Said<Printout>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let copies = printing.copies().to_string();
        let copies = cx.new(|cx| TextInput::new(cx).label(t!("Copies")).with_text(copies));
        let typed = cx.new(|cx| TextInput::new(cx).label(t!("Page numbers")));
        let edits = [&copies, &typed].map(|input| cx.observe(input, |_, _, cx| cx.notify()));
        Self {
            sideways: printing.sideways().unwrap_or_default(),
            printing,
            printers: Printers::default(),
            sheets: Sheets::default(),
            copies,
            part: Part::All,
            typed,
            said,
            focus: cx.focus_handle(),
            _walk: Walk::with_tab(window, cx),
            _edits: edits,
        }
    }

    /// What can be chosen of the pages in this document.
    fn parts(&self) -> Vec<Part> {
        let parts = [
            (Part::All, true),
            (Part::Current, self.printing.has_current()),
            (Part::Selected, self.printing.has_selected()),
            (Part::Typed, true),
        ];
        let parts = parts.into_iter().filter(|(_, there)| *there);
        parts.map(|(part, _)| part).collect()
    }

    /// The pages that are wanted, once what is typed makes sense.
    fn pages(&self, cx: &Context<Self>) -> Option<Pages> {
        match self.part {
            Part::All => Some(Pages::All),
            Part::Current => Some(Pages::Current),
            Part::Selected => Some(Pages::Selected),
            Part::Typed => Pages::typed(self.typed.read(cx).text()),
        }
    }

    /// How many copies, once that makes sense.
    fn copies(&self, cx: &Context<Self>) -> Option<u32> {
        let copies = self.copies.read(cx).text().trim().parse().ok();
        copies.filter(|copies| (1..1000).contains(copies))
    }

    /// What the person wants, once all of it makes sense.
    fn printout(&self, cx: &Context<Self>) -> Option<Printout> {
        let copies = self.copies(cx)?;
        let printout = self.printers.target()?.of(copies, self.pages(cx)?);
        let mut options = self.printers.options();
        if printout.queue().is_some() {
            options.extend(self.sheets.options(copies));
        }
        Some(printout.with(self.sideways, options))
    }

    fn print(&self, window: &mut Window, cx: &Context<Self>) {
        if let Some(printout) = self.printout(cx) {
            self.said.say(printout, window);
        }
    }
}
