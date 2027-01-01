//! What a program hears back, and how it gets there.

use std::collections::HashMap;

use ashpd::zbus::{self, Connection, Variant};
use derisk_dialogs::Answer;
use derisk_secret_exchange::Exchange;

use super::{line::Caller, prompt::Kind};

/// What changed, as gcr has it: a variant in the one every value is in.
type Changed = HashMap<&'static str, Variant<'static>>;

/// What a program is told: a yes, a no or nothing, and what goes with it.
#[derive(Default)]
pub(super) struct Said {
    reply: &'static str,
    changed: Changed,
    exchange: String,
}

impl Said {
    /// That it may ask, with the first word of the `exchange`.
    pub(super) fn first(exchange: String) -> Self {
        Self {
            exchange,
            ..Self::default()
        }
    }

    /// What the person's `answer` is in gcr's words. gnome-keyring takes a
    /// new password for a blank one unless it has a strength.
    pub(super) fn of(
        exchange: &Exchange,
        kind: Kind,
        answer: Option<Answer>,
        is_new: bool,
    ) -> Self {
        let no = Self {
            reply: "no",
            exchange: exchange.hello(),
            ..Self::default()
        };
        let Some(answer) = answer.filter(Answer::is_yes) else {
            return no;
        };
        let password = answer.field("password");
        let mut yes = match kind {
            Kind::Confirm => no,
            Kind::Password => match exchange.send(password) {
                Ok(exchange) => Self { exchange, ..no },
                Err(error) => {
                    tracing::warn!("a password was not passed on: {error}");
                    return no;
                }
            },
        };
        yes.reply = "yes";
        if let Some((_, on)) = answer.choices().first() {
            yes = yes.with("choice-chosen", (on == "true").into());
        }
        if is_new {
            let strength = i32::from(!password.is_empty());
            yes = yes.with("password-strength", strength.into());
        }
        yes
    }

    fn with(mut self, name: &'static str, value: Variant<'static>) -> Self {
        let value = Variant::Variant(Box::new(value));
        self.changed.insert(name, value);
        self
    }
}

impl Caller {
    /// Tells it that it may ask, or what was answered: whether it heard.
    pub(super) async fn tell(&self, connection: &Connection, said: Said) -> bool {
        let body = (said.reply, said.changed, said.exchange);
        let told = self.call(connection, "PromptReady", &body).await;
        told.inspect_err(|error| tracing::info!("a password prompt is gone: {error}"))
            .is_ok()
    }

    pub(super) async fn call(
        &self,
        connection: &Connection,
        method: &str,
        body: &(impl serde::Serialize + zbus::wire::DynamicType),
    ) -> zbus::Result<()> {
        let to = Some(self.name());
        let interface = Some("org.gnome.keyring.internal.Prompter.Callback");
        let reply = connection.call_method(to, self.path(), interface, method, body);
        reply.await.map(drop)
    }
}
