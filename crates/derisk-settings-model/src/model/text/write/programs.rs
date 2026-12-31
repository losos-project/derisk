//! Writing what is private, what is searched and which programs are used.

use super::group;
use crate::{
    assistant::AssistantPrefs,
    model::{Defaults, FileSearch, Graphics, MachinePrefs, Privacy, PrivacyDisplay},
};

impl Privacy {
    pub(super) fn lines(self) -> String {
        group(
            "privacy",
            &[
                ("location", &self.devices.location),
                ("camera", &self.devices.camera),
                ("microphone", &self.devices.microphone),
                ("remember_recent", &self.remember_recent),
                ("empty_trash_days", &self.empty_trash_days),
                // Nothing counts anybody. A LosOS Desktop from before 31
                // December 2026 still does, unless the file says this.
                ("usage_ping", &false),
                ("redact_screenshots", &self.redact_screenshots),
            ],
        )
    }
}

impl PrivacyDisplay {
    pub(super) fn lines(&self) -> String {
        group(
            "privacy_display",
            &[
                ("enabled", &self.enabled),
                ("passwords", &self.when.passwords),
                ("notifications", &self.when.notifications),
                ("apps", &self.apps.join(",")),
                ("maximum", &self.maximum),
            ],
        )
    }
}

impl FileSearch {
    pub(super) fn lines(&self) -> String {
        let folders = self
            .folders
            .iter()
            .map(|folder| folder.display().to_string());
        let folders: Vec<String> = folders.collect();
        group(
            "search",
            &[("index", &self.index), ("folders", &folders.join(","))],
        )
    }
}

impl Defaults {
    pub(super) fn lines(&self) -> String {
        group(
            "defaults",
            &[
                ("browser", &self.browser),
                ("search", &self.search.map_or("", |engine| engine.as_str())),
            ],
        )
    }
}

impl MachinePrefs {
    pub(super) fn lines(&self) -> String {
        group(
            "machines",
            &[("open_apps_in", &self.open_apps_in), ("show", &self.show)],
        )
    }
}

impl Graphics {
    pub(super) fn lines(&self) -> String {
        group("graphics", &[("off", &self.off.join(","))])
    }
}

impl AssistantPrefs {
    pub(super) fn lines(&self) -> String {
        group(
            "assistant",
            &[
                ("use_model", &self.use_model),
                ("url", &self.url),
                ("model", &self.model),
            ],
        )
    }
}
