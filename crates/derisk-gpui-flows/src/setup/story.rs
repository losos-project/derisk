//! Where in the picture the setup is, and the answers as one sentence.

use derisk_install::locale;
use derisk_nearest::Nearest;
use derisk_setup::{Setup, Step};

use derisk_gpui_wizard::Sentence;

/// The setup's state, as a scene reads it.
#[derive(Clone, Copy)]
pub struct Story<'a>(pub &'a Setup);

impl Story<'_> {
    /// The page, and past the last one how much of it is saved.
    pub fn at(self) -> f32 {
        let page: f32 = self.0.step.index().nearest();
        page + self.worked()
    }

    fn worked(self) -> f32 {
        let Some(applying) = &self.0.applying else {
            return 0.0;
        };
        if self.0.step != Step::Applying {
            0.0
        } else if applying.done {
            1.0
        } else {
            let behind: f32 = applying.current.nearest();
            let tasks: f32 = applying.tasks.len().max(1).nearest();
            behind / tasks
        }
    }

    /// Whether saving the answers failed.
    pub fn failed(self) -> bool {
        self.0.applying.as_ref().is_some_and(|a| a.failed)
    }

    /// The answers so far, blacked out as they are saved.
    pub fn sentence(self, worked: f32) -> Sentence {
        let state = self.0;
        let language = state
            .language
            .and_then(|i| state.languages.get(i))
            .map_or("English", |language| &language.name);
        let layout = state
            .layout
            .and_then(|i| state.layouts.get(i))
            .map_or("the usual layout", |layout| &layout.description);
        let zone = state
            .zone
            .and_then(|i| state.zones.get(i))
            .map_or("some time zone".into(), |zone| {
                locale::time_zone_label(zone)
            });
        let status = state.wifi.status();
        let network = match &status.connected {
            Some(name) if status.online => name.as_str(),
            _ if status.online => "a cable",
            _ => "nothing yet",
        };
        let name = if state.account.real_name.is_empty() {
            "myself"
        } else {
            &state.account.real_name
        };
        Sentence::new(state.step.index(), worked)
            .say("I read ")
            .gap(0, language)
            .say(", type in ")
            .gap(1, layout)
            .say(", live by ")
            .gap(2, &zone)
            .say(", go online through ")
            .gap(3, network)
            .say(" and sign in as ")
            .gap(4, name)
            .say(" with ")
            .secret(4, "a password")
            .say(".")
    }
}
