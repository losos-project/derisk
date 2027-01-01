//! Where in the picture the install is, and the install as one sentence.

use derisk_installer::{Installer, Step};
use derisk_nearest::Nearest;
use derisk_words::t;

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
        let disk = state.disks.summary();
        let disk = disk.unwrap_or_else(|| t!("a disk").into());
        let rest = if state.disks.chosen().count() > 1 {
            t!("everything else on them")
        } else {
            t!("everything else on it")
        };
        let source = if state.release.is_some() {
            t!("the release disk")
        } else {
            t!("the network")
        };
        let asked = if state.pin.wanted {
            t!("a PIN")
        } else {
            t!("nothing")
        };
        let words = if state.encryption {
            t!(
                "Fetch %{system} from %{source}, put it on %{disk}, ask for %{pin} at every start and erase %{rest}."
            )
        } else {
            t!("Fetch %{system} from %{source}, put it on %{disk} and erase %{rest}.")
        };
        Sentence::new(page, worked).tell(words, |sentence, gap| match gap {
            "system" => sentence.gap(0, &state.name),
            "source" => sentence.gap(1, source),
            "disk" => sentence.gap(2, &disk),
            "pin" => sentence.gap(3, asked),
            _ => sentence.gap(4, rest),
        })
    }
}
