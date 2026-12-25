//! The Users page: who it lists, and the person being added.

use derisk_accounts::users::{NewPerson, Person, group_members, last_admin, parse_people};

// Shaped as userdbctl prints homed's records: the service and the home
// area's state are in the status section, under the machine ID.
const USERDB: &str = "\u{1e}{\"userName\":\"ada\",\"realName\":\"Ada Lovelace\",\
    \"memberOf\":[\"wheel\",\"networkmanager\"],\"status\":{\"4d25\":\
    {\"state\":\"inactive\",\"service\":\"io.systemd.Home\"}}}\n\
    \u{1e}{\"userName\":\"bob\",\"realName\":\"Bob\",\"status\":{\"4d25\":\
    {\"state\":\"active\",\"service\":\"io.systemd.Home\"}}}\n\
    \u{1e}{\"userName\":\"old\",\"realName\":\"\"}\n";

#[test]
fn people_come_from_userdb_with_their_role() {
    let people = parse_people(USERDB, &["old".into()]);
    let names: Vec<_> = people.iter().map(Person::display_name).collect();
    assert_eq!(names, ["Ada Lovelace", "Bob", "old"]);
    assert!(people[0].admin && people[0].homed);
    assert!(!people[1].admin);
    // Bob is signed in; Ada's home area is closed.
    assert!(people[1].in_use && !people[0].in_use);
    // /etc/group makes a passwd user an administrator; homed doesn't
    // keep them, so the page leaves them alone.
    assert!(people[2].admin && !people[2].homed);
    assert_eq!(people[1].initial(), "B");
}

#[test]
fn group_file_members_are_read() {
    let group = "root:x:0:\nwheel:x:1:ada, bob\nusers:x:100:carol\n";
    assert_eq!(
        group_members(group, "wheel").collect::<Vec<_>>(),
        ["ada", "bob"]
    );
    assert_eq!(group_members(group, "root").count(), 0);
}

#[test]
fn the_role_changes_only_wheel() {
    let people = parse_people(USERDB, &[]);
    let ada = &people[0];
    assert_eq!(ada.groups_with_admin(false), ["networkmanager"]);
    assert_eq!(ada.groups_with_admin(true), ["wheel", "networkmanager"]);
}

#[test]
fn the_last_administrator_stays_one() {
    let people = parse_people(USERDB, &[]);
    assert!(last_admin(&people, &people[0]).is_some());
    assert!(last_admin(&people, &people[1]).is_none());
    let both = parse_people(USERDB, &["bob".into()]);
    assert!(last_admin(&both, &both[0]).is_none());
}

#[test]
fn a_new_person_is_checked_before_anything_runs() {
    let mut new = NewPerson::default();
    assert_eq!(new.problem([]), Some("Enter their name."));
    new.set_real_name("Bob Builder".into());
    assert_eq!(new.user_name, "bob");
    assert!(new.problem(["bob"]).unwrap().contains("already"));
    assert_eq!(new.problem([]), Some("Choose a password for them."));
    new.password = "correct horse".into();
    assert_eq!(new.problem([]), Some("The passwords do not match."));
    new.confirm = "correct horse".into();
    assert_eq!(new.problem([]), None);
    assert!(!format!("{new:?}").contains("horse"));
}
