//! Telling an app who the person is.

use std::{collections::HashMap, os::unix::fs::MetadataExt as _};

use ashpd::zbus::{Connection, fdo, interface, message::Header, wire::OwnedObjectPath};
use derisk_dialogs::{Answer, Field, Question};
use derisk_words::t;

use crate::{
    apps::Apps,
    dialogs::Dialogs,
    options::Options,
    request::{End, Reply, Request},
};

/// What this system calls the person.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Person {
    /// The name of their account.
    account: String,
    /// Their own.
    name: String,
}

impl Person {
    /// Whoever this service runs for.
    async fn here() -> Self {
        let Ok(process) = std::fs::metadata("/proc/self") else {
            return Self::default();
        };
        // systemd-homed's people are in no file.
        let asked = tokio::process::Command::new("getent")
            .args(["passwd", &process.uid().to_string()])
            .output();
        let said = asked.await.map_or_default(|said| said.stdout);
        Self::read(&String::from_utf8_lossy(&said))
    }

    /// The person on a `line` of the password file.
    fn read(line: &str) -> Self {
        let mut fields = line.trim_end().split(':');
        let account = fields.next().unwrap_or_default().to_owned();
        let all = fields.nth(3).unwrap_or_default();
        Self {
            account,
            name: all.split(',').next().unwrap_or_default().to_owned(),
        }
    }
}

/// `org.freedesktop.impl.portal.Account`: the person's name and account, as
/// they leave them in the dialog. `LosOS` has no picture of them to give.
pub struct Account {
    dialogs: Dialogs,
}

#[interface(name = "org.freedesktop.impl.portal.Account", crate = "ashpd::zbus")]
impl Account {
    #[zbus(out_args("response", "results"))]
    async fn get_user_information(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        handle: OwnedObjectPath,
        app_id: &str,
        window: &str,
        mut options: Options,
    ) -> fdo::Result<Reply> {
        let request = Request::from(&header, connection, &self.dialogs).await?;
        // Who asks for a machine says who its person is, as that is not who
        // this runs for. The frontend hands on neither option of an app's.
        let person = match options.take::<String>("account") {
            Some(account) => Person {
                account,
                name: options.text("name"),
            },
            None => self.dialogs.on_runtime(Person::here()).await,
        };
        let question = Question::new(t!("Tell %{app} who you are?", app = Apps::name(app_id)))
            .from_app(app_id, window)
            .because("", options.text("reason"))
            .buttons(t!("Share"), t!("Cancel"))
            .icon("avatar-default-symbolic")
            .field(Field::new("name", t!("Name"), person.name))
            .field(Field::new("id", t!("Account"), person.account));
        let answer = request.show(&handle, async |window| {
            window.ask::<_, Answer>("ask", &question, &[]).await
        });
        Ok(match answer.await? {
            Some(answer) if answer.is_yes() => {
                let told = ["id", "name", "image"];
                let results = told.map(|id| (id, answer.field(id).to_owned().into()));
                (End::Done as u32, HashMap::from(results))
            }
            Some(_) => End::Declined.reply(),
            None => End::Closed.reply(),
        })
    }
}

impl Account {
    /// The portal, which asks in `dialogs`.
    #[must_use]
    pub const fn new(dialogs: Dialogs) -> Self {
        Self { dialogs }
    }
}

#[cfg(test)]
mod tests;
