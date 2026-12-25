//! Who has an account, as userdbctl and `/etc/group` say.

use super::{ADMIN_GROUP, Person};

/// Reads `userdbctl user --disposition=regular --json=short` output: one
/// JSON record per person, possibly with RS separators. `wheel` lists the
/// administrators `/etc/group` names, for accounts whose record does not
/// carry its groups (an /etc/passwd user). Sorted by user name.
pub fn parse_people(userdbctl_json: &str, wheel: &[String]) -> Vec<Person> {
    let text = userdbctl_json.replace('\u{1e}', "\n");
    let mut people: Vec<Person> = serde_json::Deserializer::from_str(&text)
        .into_iter::<serde_json::Value>()
        .map_while(Result::ok)
        .filter_map(|record| {
            let user_name = record.get("userName")?.as_str()?.to_owned();
            let text = |key: &str| {
                record
                    .get(key)
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_owned()
            };
            let groups: Vec<String> = record
                .get("memberOf")
                .and_then(|v| v.as_array())
                .map(|list| {
                    list.iter()
                        .filter_map(|g| g.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            let admin = groups.iter().any(|g| g == ADMIN_GROUP) || wheel.contains(&user_name);
            // homed says it keeps the account, and what state the home
            // area is in, in the record's status section, one entry per
            // machine ID; this machine's is the only one a local record has.
            let status: Vec<&serde_json::Value> = record
                .get("status")
                .and_then(|v| v.as_object())
                .into_iter()
                .flat_map(|machines| machines.values())
                .collect();
            let homed = status
                .iter()
                .any(|s| s.get("service").and_then(|v| v.as_str()) == Some("io.systemd.Home"));
            let in_use = status
                .iter()
                .filter_map(|s| s.get("state")?.as_str())
                .any(|state| !CLOSED_STATES.contains(&state));
            Some(Person {
                real_name: text("realName"),
                homed,
                in_use,
                user_name,
                groups,
                admin,
            })
        })
        .collect();
    people.sort_by(|a, b| a.user_name.cmp(&b.user_name));
    people.dedup_by(|a, b| a.user_name == b.user_name);
    people
}

/// homed's states for a home area that is closed and idle; in every other
/// one it is open or busy, and `homectl remove` refuses it.
const CLOSED_STATES: &[&str] = &["unfixated", "absent", "inactive", "dirty"];

/// The members of `group` in `/etc/group`-style text.
pub fn group_members<'a>(group_file: &'a str, group: &'a str) -> impl Iterator<Item = &'a str> {
    group_file
        .lines()
        .filter(move |line| line.split(':').next() == Some(group))
        .flat_map(|line| line.split(':').nth(3).unwrap_or_default().split(','))
        .map(str::trim)
        .filter(|name| !name.is_empty())
}
