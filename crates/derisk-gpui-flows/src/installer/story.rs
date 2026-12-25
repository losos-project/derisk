//! Where in the picture the install is, and the install as one sentence.

use derisk_installer::{Installer, Step};
use derisk_nearest::Nearest;

use derisk_gpui_wizard::Sentence;

/// The installer's state, as a scene reads it.
#[derive(Clone, Copy)]
pub struct Story<'a>(pub &'a Installer);

impl Story<'_> {
    /// The page, and past the last one how far the install is.
    pub fn at(self) -> f32 {
        if let Some(page) = self.0.step.index() {
            return page.nearest();
        }
        let pages: f32 = Step::PAGES.len().nearest();
        pages + self.worked()
    }

    /// The share of the steps behind, with what is known of the current one.
    fn worked(self) -> f32 {
        let install = &self.0.install;
        if install.done {
            return 1.0;
        }
        let steps: f32 = install.labels.len().max(1).nearest();
        let behind: f32 = install.current.nearest();
        ((behind + install.fraction.unwrap_or(0.0)) / steps).min(0.99)
    }

    /// What is about to happen, each page's answer in its gap, and the
    /// install blacking it out.
    pub fn sentence(self, worked: f32) -> Sentence {
        let state = self.0;
        let page = state.step.index().unwrap_or(Step::PAGES.len());
        let disk = state.disks.summary().unwrap_or_else(|| "a disk".into());
        let rest = if state.disks.chosen().count() > 1 {
            "everything else on them"
        } else {
            "everything else on it"
        };
        let mut sentence = Sentence::new(page, worked)
            .say("Fetch ")
            .gap(0, &state.name)
            .say(" from ");
        sentence = if state.release.is_some() {
            sentence.gap(1, "the release disk")
        } else {
            sentence.gap(1, "the network")
        };
        sentence = sentence.say(", put it on ").gap(2, &disk);
        if state.encryption {
            let asked = if state.pin.wanted { "a PIN" } else { "nothing" };
            sentence = sentence
                .say(", ask for ")
                .gap(3, asked)
                .say(" at every start");
        }
        sentence.say(" and erase ").gap(4, rest).say(".")
    }
}
