//! How the pages come out on the sheets, which CUPS does for any printer.

use derisk_words::t;
use gpui::{Context, Div, ParentElement as _, div};
use mcsapi_components_gpui::Switch;

use super::Print;

/// What the person set of that.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sheets {
    /// Whether a copy is finished before the next one starts.
    collate: bool,
    /// Whether the last page comes first.
    reverse: bool,
    /// How many pages go on a side, as one of `counts`.
    count: usize,
}

impl Default for Sheets {
    fn default() -> Self {
        Self {
            collate: true,
            reverse: false,
            count: 0,
        }
    }
}

impl Sheets {
    /// How many pages CUPS can put on a side.
    const fn counts() -> [u8; 6] {
        [1, 2, 4, 6, 9, 16]
    }

    /// What `lp` is told for so many `copies`, if it is not the usual.
    pub(super) fn options(self, copies: u32) -> Vec<(String, String)> {
        let count = Self::counts().get(self.count).copied().unwrap_or(1);
        let options = [
            (copies > 1, "collate", self.collate.to_string()),
            (self.reverse, "outputorder", "reverse".to_owned()),
            (count > 1, "number-up", count.to_string()),
        ];
        let options = options.into_iter().filter(|(is_told, ..)| *is_told);
        options
            .map(|(_, name, value)| (name.to_owned(), value))
            .collect()
    }
}

impl Print {
    /// The rows for the sheets, where CUPS prints them.
    pub(super) fn sheets(&self, cx: &mut Context<Self>) -> Vec<Div> {
        let counts = Sheets::counts().map(|count| count.to_string()).into();
        let count = Some(self.sheets.count);
        let list = Self::list(
            "count",
            t!("Per sheet"),
            counts,
            count,
            cx,
            |this, chosen, _| this.sheets.count = chosen,
        );
        let reverse = Self::switch(
            "reverse",
            t!("Reverse"),
            self.sheets.reverse,
            cx,
            |this, on| {
                this.sheets.reverse = on;
            },
        );
        let collate = (self.copies(cx) > Some(1)).then(|| {
            Self::switch(
                "collate",
                t!("Collate"),
                self.sheets.collate,
                cx,
                |this, on| {
                    this.sheets.collate = on;
                },
            )
        });
        collate.into_iter().chain([reverse, list]).collect()
    }

    /// A switch in a row, which `set` turns.
    fn switch(
        id: &'static str,
        label: &str,
        on: bool,
        cx: &mut Context<Self>,
        set: impl Fn(&mut Self, bool) + 'static,
    ) -> Div {
        let change = cx.listener(move |this, on: &bool, _, cx| {
            set(this, *on);
            cx.notify();
        });
        let switch = Switch::new(id, on).label(label.to_owned());
        div().child(switch.on_change(change))
    }
}
