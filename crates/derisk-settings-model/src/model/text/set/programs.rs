//! Setting what is private, what is searched and which programs are used.

use std::path::PathBuf;

use super::{list, put};
use crate::{
    assistant::{AssistantPrefs, model_name, model_server_url},
    choice::SearchEngine,
    model::{
        Defaults, FileSearch, Graphics, MachinePrefs, Privacy, PrivacyDisplay, machine_name,
        privacy::app_id,
        text::{parse_bool, parse_in},
    },
};

impl Privacy {
    pub(super) fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            "location" => put(&mut self.devices.location, parse_bool(value)),
            "camera" => put(&mut self.devices.camera, parse_bool(value)),
            "microphone" => put(&mut self.devices.microphone, parse_bool(value)),
            "remember_recent" => put(&mut self.remember_recent, parse_bool(value)),
            "empty_trash_days" => put(&mut self.empty_trash_days, parse_in(value, 0, 365)),
            "ping" => put(&mut self.ping, parse_bool(value)),
            // The switch before that one. It was on for everyone, so it says
            // nothing about what the person wants.
            "usage_ping" => true,
            "redact_screenshots" => put(&mut self.redact_screenshots, parse_bool(value)),
            _ => false,
        }
    }
}

impl PrivacyDisplay {
    pub(super) fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            "enabled" => put(&mut self.enabled, parse_bool(value)),
            "passwords" => put(&mut self.when.passwords, parse_bool(value)),
            "notifications" => put(&mut self.when.notifications, parse_bool(value)),
            "maximum" => put(&mut self.maximum, parse_bool(value)),
            "apps" => put(
                &mut self.apps,
                list(value, |id| app_id(id).then(|| id.to_owned())),
            ),
            _ => false,
        }
    }
}

impl FileSearch {
    pub(super) fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            "index" => put(&mut self.index, parse_bool(value)),
            // Absolute paths; empty means home alone.
            "folders" => put(
                &mut self.folders,
                list(value, |p| {
                    Some(PathBuf::from(p)).filter(|p| p.is_absolute())
                }),
            ),
            _ => false,
        }
    }
}

impl Defaults {
    pub(super) fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            // A desktop file ID, which is a file name: never a path.
            "browser" => put(
                &mut self.browser,
                Some(value.to_owned()).filter(|v| {
                    v.is_empty() || (v.ends_with(".desktop") && !v.contains(['/', ';', '\\']))
                }),
            ),
            "search" if value.is_empty() => put(&mut self.search, Some(None)),
            "search" => put(&mut self.search, SearchEngine::parse(value).map(Some)),
            _ => false,
        }
    }
}

impl MachinePrefs {
    pub(super) fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            "open_apps_in" => put(
                &mut self.open_apps_in,
                Some(value.to_owned()).filter(|v| v.is_empty() || machine_name(v)),
            ),
            "show" => put(&mut self.show, parse_bool(value)),
            _ => false,
        }
    }
}

impl Graphics {
    pub(super) fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            "off" => put(
                &mut self.off,
                list(value, |id| app_id(id).then(|| id.to_owned())),
            ),
            _ => false,
        }
    }
}

impl AssistantPrefs {
    pub(super) fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            "use_model" => put(&mut self.use_model, parse_bool(value)),
            "url" => put(
                &mut self.url,
                Some(value.trim_end_matches('/').to_owned()).filter(|u| model_server_url(u)),
            ),
            "model" => put(
                &mut self.model,
                Some(value.to_owned()).filter(|m| model_name(m)),
            ),
            _ => false,
        }
    }
}
