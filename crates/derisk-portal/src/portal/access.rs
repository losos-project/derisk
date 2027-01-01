//! Whether an app may do something: use the camera, know where the person
//! is, open a folder.

use std::collections::HashMap;

use ashpd::zbus::{
    Connection, fdo, interface,
    message::Header,
    wire::{OwnedObjectPath, Type},
};
use derisk_dialogs::{Answer, Choice, Question};
use serde::Deserialize;

use crate::{
    dialogs::Dialogs,
    options::Options,
    request::{End, Reply, Request},
};

/// A choice as the portal has it: its ID, its label, the options' IDs and
/// labels, and the ID of the one that is on.
type Asked = (String, String, Vec<(String, String)>, String);

/// What the frontend, or `LosOS`, asks the person for an app.
#[derive(Deserialize, Type)]
#[zbus(crate = "ashpd::zbus::wire")]
struct Call {
    handle: OwnedObjectPath,
    app_id: String,
    parent_window: String,
    title: String,
    subtitle: String,
    body: String,
    options: Options,
}

impl Call {
    fn choices(&mut self) -> Vec<Choice> {
        let choices = self.options.take::<Vec<Asked>>("choices");
        let choices = choices.unwrap_or_default().into_iter();
        choices
            .map(|(id, label, options, chosen)| Choice {
                chosen: match options.first() {
                    Some((first, _)) if chosen.is_empty() => first.clone(),
                    _ => chosen,
                },
                id,
                label,
                options,
            })
            .collect()
    }

    fn question(mut self) -> Question {
        let [grant, deny, icon] =
            ["grant_label", "deny_label", "icon"].map(|name| self.options.text(name));
        let choices = self.choices();
        Question::new(self.title)
            .from_app(self.app_id, self.parent_window)
            .because(self.subtitle, self.body)
            .buttons(grant, deny)
            .icon(icon)
            .choices(choices)
    }
}

/// `org.freedesktop.impl.portal.Access`. The window is this program's and the
/// answer goes to the frontend, so no app can give it itself.
pub struct Access {
    dialogs: Dialogs,
}

#[interface(name = "org.freedesktop.impl.portal.Access", crate = "ashpd::zbus")]
impl Access {
    #[zbus(out_args("response", "results"))]
    async fn access_dialog(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        call: Call,
    ) -> fdo::Result<Reply> {
        let request = Request::from(&header, connection, &self.dialogs).await?;
        let handle = call.handle.clone();
        let question = call.question();
        let answer = request.show(&handle, async |window| {
            window.ask::<_, Answer>("ask", &question, &[]).await
        });
        Ok(match answer.await? {
            Some(answer) if answer.is_yes() => {
                let choices = answer.choices().to_vec();
                let results = HashMap::from([("choices", choices.into())]);
                (End::Done as u32, results)
            }
            Some(_) => End::Declined.reply(),
            None => End::Closed.reply(),
        })
    }
}

impl Access {
    /// The portal, which asks in `dialogs`.
    #[must_use]
    pub const fn new(dialogs: Dialogs) -> Self {
        Self { dialogs }
    }
}
