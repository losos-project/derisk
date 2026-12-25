//! Time zones: the ones on offer, how each reads, and the machine's own.

use std::{fs, path::Path};

use super::output;

/// The time zones `timedatectl` knows, such as `Europe/Bratislava`.
pub fn installed_time_zones() -> Vec<String> {
    let mut zones: Vec<String> = output(&["timedatectl", "list-timezones", "--no-pager"])
        .lines()
        .map(str::trim)
        .filter(|z| !z.is_empty())
        .map(str::to_owned)
        .collect();
    if zones.is_empty() {
        zones.push("UTC".into());
    }
    zones
}

/// The time zone the machine is in now: where /etc/localtime points under
/// a `zoneinfo` directory, or UTC.
#[must_use]
pub fn current_time_zone() -> String {
    fs::read_link("/etc/localtime")
        .ok()
        .and_then(|target| time_zone_of(&target))
        .unwrap_or_else(|| "UTC".into())
}

/// The zone name in a path into a zoneinfo tree.
#[must_use]
pub fn time_zone_of(target: &Path) -> Option<String> {
    let text = target.to_string_lossy();
    let (_, zone) = text.split_once("zoneinfo/")?;
    (!zone.is_empty()).then(|| zone.to_owned())
}

/// How a time zone reads in a list: `Europe/Bratislava` becomes
/// `Bratislava, Europe`, and underscores become spaces, so typing a city
/// finds it.
#[must_use]
pub fn time_zone_label(zone: &str) -> String {
    let pretty = zone.replace('_', " ");
    match pretty.rsplit_once('/') {
        Some((region, city)) => format!("{city}, {}", region.replace('/', ", ")),
        None => pretty,
    }
}

/// The command that sets the time zone.
#[must_use]
pub fn set_time_zone_argv(zone: &str) -> Vec<String> {
    vec!["timedatectl".into(), "set-timezone".into(), zone.into()]
}
