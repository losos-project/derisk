//! The people the login screen offers.

use serde_json::Value;

/// Someone the greeter offers to log in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoginUser {
    /// Their user name, which PAM is asked about.
    pub name: String,
    /// Their full name, or empty.
    pub real_name: String,
    /// Their running session on this seat, by logind ID: picking them goes
    /// back to it, where their own lock screen asks for the password.
    pub session: Option<String>,
}

impl LoginUser {
    /// What the list calls them.
    #[must_use]
    pub fn display_name(&self) -> &str {
        if self.real_name.trim().is_empty() {
            &self.name
        } else {
            &self.real_name
        }
    }
}

/// Regular users, from userdb (which includes systemd-homed's) and then
/// /etc/passwd, sorted and without repeats, each with their running session
/// on this seat if they have one.
#[must_use]
pub fn regular_users() -> Vec<LoginUser> {
    let output = |program: &str, args: &[&str]| {
        std::process::Command::new(program)
            .args(args)
            .stderr(std::process::Stdio::null())
            .output()
            .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
            .unwrap_or_default()
    };
    let mut users: Vec<LoginUser> = userdb_users(&output(
        "userdbctl",
        &[
            "user",
            "--disposition=regular",
            "--json=short",
            "--no-pager",
        ],
    ))
    .collect();
    if let Ok(passwd) = std::fs::read_to_string("/etc/passwd") {
        users.extend(passwd_users(&passwd));
    }
    // userdb comes first, so its record (with the full name) is the one
    // kept when /etc/passwd lists the same person.
    users.sort_by(|a, b| a.name.cmp(&b.name));
    users.dedup_by(|later, first| later.name == first.name);
    let sessions = output("loginctl", &["list-sessions", "--json=short", "--no-pager"]);
    for (name, id) in seat_sessions(&sessions) {
        if let Some(user) = users.iter_mut().find(|u| u.name == name) {
            user.session.get_or_insert(id);
        }
    }
    users
}

/// People in `userdbctl user --json=short` output: one JSON object per
/// record, possibly with RS separators.
pub fn userdb_users(json: &str) -> impl Iterator<Item = LoginUser> {
    let text = json.replace('\u{1e}', "\n");
    let records: Vec<Value> = serde_json::Deserializer::from_str(&text)
        .into_iter::<Value>()
        .map_while(std::result::Result::ok)
        .collect();
    records.into_iter().filter_map(|record| {
        Some(LoginUser {
            name: record.get("userName")?.as_str()?.to_owned(),
            real_name: record
                .get("realName")
                .and_then(|n| n.as_str())
                .unwrap_or_default()
                .to_owned(),
            session: None,
        })
    })
}

/// Users in /etc/passwd in the regular UID range (1000–60000, systemd's and
/// most distributions') that have a login shell, with the full name from
/// the comment field.
pub fn passwd_users(passwd: &str) -> impl Iterator<Item = LoginUser> + '_ {
    passwd.lines().filter_map(|line| {
        let fields: Vec<&str> = line.split(':').collect();
        let uid: u32 = fields.get(2)?.parse().ok()?;
        let shell = fields.get(6)?;
        let login = !shell.ends_with("/nologin") && !shell.ends_with("/false");
        ((1000..=60000).contains(&uid) && login).then(|| LoginUser {
            name: fields[0].to_owned(),
            real_name: fields
                .get(4)
                .and_then(|gecos| gecos.split(',').next())
                .unwrap_or_default()
                .to_owned(),
            session: None,
        })
    })
}

/// The user sessions on seat0 in `loginctl list-sessions --json=short`
/// output, as (user, session ID): the desktops someone left running, which
/// the greeter goes back to rather than starting a second one.
pub fn seat_sessions(json: &str) -> impl Iterator<Item = (String, String)> {
    let list: Vec<Value> = serde_json::from_str(json).unwrap_or_default();
    list.into_iter().filter_map(|session| {
        let text = |key: &str| session.get(key)?.as_str().map(str::to_owned);
        let ours = text("class").as_deref() == Some("user")
            && text("seat").as_deref() == Some("seat0")
            // A session logind is closing (its user logged out) is not
            // one to go back to.
            && text("state").as_deref() != Some("closing");
        ours.then(|| Some((text("user")?, text("session")?)))
            .flatten()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwd_offers_people_not_services() {
        let passwd = "root:x:0:0::/root:/bin/sh\n\
                      greeter:x:996:996::/var/empty:/bin/sh\n\
                      alice:x:1000:100::/home/alice:/bin/bash\n\
                      backup:x:1001:1001::/:/usr/sbin/nologin\n\
                      nobody:x:65534:65534::/:/bin/false\n";
        let users: Vec<_> = passwd_users(passwd).collect();
        assert_eq!(users.len(), 1);
        assert_eq!(users[0].name, "alice");
    }

    #[test]
    fn full_names_come_from_userdb_and_passwd() {
        let userdb = "\u{1e}{\"userName\":\"ada\",\"realName\":\"Ada Lovelace\"}\n\
                      \u{1e}{\"userName\":\"bob\"}\n";
        let users: Vec<_> = userdb_users(userdb).collect();
        assert_eq!(users[0].display_name(), "Ada Lovelace");
        assert_eq!(users[1].display_name(), "bob");
        let passwd = "carol:x:1000:100:Carol Danvers,,,:/home/carol:/bin/bash\n";
        assert_eq!(
            passwd_users(passwd).next().unwrap().real_name,
            "Carol Danvers"
        );
    }

    #[test]
    fn running_desktops_are_the_seats_user_sessions() {
        // systemd 261's `loginctl list-sessions --json=short`.
        let json = r#"[
            {"session":"2","uid":1000,"user":"ada","seat":"seat0","leader":901,"class":"user","tty":"tty1","idle":true,"since":null,"state":"active"},
            {"session":"c1","uid":994,"user":"derisk-greeter","seat":"seat0","leader":950,"class":"greeter","tty":"tty2","idle":false,"since":null,"state":"online"},
            {"session":"4","uid":1001,"user":"bob","seat":null,"leader":990,"class":"user","tty":"pts/0","idle":false,"since":null,"state":"active"},
            {"session":"5","uid":1002,"user":"carol","seat":"seat0","leader":991,"class":"user","tty":"tty3","idle":false,"since":null,"state":"closing"}
        ]"#;
        assert_eq!(
            seat_sessions(json).collect::<Vec<_>>(),
            [("ada".to_owned(), "2".to_owned())]
        );
        assert_eq!(seat_sessions("").count(), 0);
    }
}
