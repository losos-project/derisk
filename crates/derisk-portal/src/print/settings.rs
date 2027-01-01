//! What the person set, in GTK's words, which every app that prints through
//! the portal is told.

use std::collections::HashMap;

use ashpd::zbus::Variant;
use derisk_dialogs::{Pages, Printout};

use super::paper::Paper;
use crate::options::Options;

/// Settings by their names, as the bus carries them.
type Named = HashMap<String, Variant<'static>>;

/// How a document is printed, and on what.
pub(crate) struct Told {
    settings: Named,
    setup: Named,
}

impl Told {
    /// What `printout` changes in the `settings` and the page `setup` that
    /// the app came with.
    pub(crate) fn of(printout: &Printout, settings: Options, setup: Options) -> Self {
        let (mut settings, mut setup) = (settings.into_named(), setup.into_named());
        // Where it goes is none of the app's business, and the rest is for
        // CUPS alone, or the app would do it as well.
        for name in ["output-uri", "collate", "reverse", "number-up"] {
            settings.remove(name);
        }
        let paper = printout.option("PageSize").and_then(Paper::named);
        let turned = if printout.is_sideways() {
            "landscape"
        } else {
            "portrait"
        };
        let set = |to: &mut Named, name: &str, value: Variant<'static>| {
            to.insert(name.to_owned(), value);
        };
        if let Some(paper) = &paper {
            for name in ["PPDName", "Name", "DisplayName"] {
                set(&mut setup, name, paper.name().to_owned().into());
            }
            set(&mut setup, "Width", paper.width().into());
            set(&mut setup, "Height", paper.height().into());
        }
        set(&mut setup, "Orientation", turned.into());
        for (name, value) in Self::words(printout, paper.as_ref(), turned) {
            set(&mut settings, name, value.into());
        }
        Self { settings, setup }
    }

    fn words(
        printout: &Printout,
        paper: Option<&Paper>,
        turned: &str,
    ) -> HashMap<&'static str, String> {
        let pages = match printout.pages() {
            Pages::All => "all",
            Pages::Current => "current",
            Pages::Selected => "selection",
            Pages::Some(_) => "ranges",
        };
        let mut words = HashMap::from([
            // CUPS makes the copies, or the app would make them as well.
            ("n-copies", "1".to_owned()),
            ("print-pages", pages.to_owned()),
            ("orientation", turned.to_owned()),
            ("output-file-format", "pdf".to_owned()),
        ]);
        let printer = printout.queue().map(|queue| ("printer", queue.to_owned()));
        // GTK counts from zero.
        let numbers = printout.pages().numbers(0);
        words.extend(printer);
        words.extend(numbers.map(|numbers| ("page-ranges", numbers)));
        if let Some(paper) = paper {
            words.insert("paper-format", paper.name().to_owned());
            words.insert("paper-width", paper.width().to_string());
            words.insert("paper-height", paper.height().to_string());
        }
        if let Some(colour) = printout.option("ColorModel") {
            words.insert("use-color", (!colour.contains("Gray")).to_string());
        }
        let duplex = printout.option("Duplex").map(|duplex| match duplex {
            "DuplexNoTumble" => "vertical",
            "DuplexTumble" => "horizontal",
            _ => "simplex",
        });
        words.extend(duplex.map(|duplex| ("duplex", duplex.to_owned())));
        words
    }

    /// The settings and the page setup.
    pub(crate) fn into_parts(self) -> (Variant<'static>, Variant<'static>) {
        (self.settings.into(), self.setup.into())
    }
}
