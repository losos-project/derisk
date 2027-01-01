//! The passwords that gnome-keyring and GPG need, asked in derisk's dialogs.
//!
//! Both have gcr ask, which looks for `org.gnome.keyring.SystemPrompter` on
//! the session bus. A program says that it wants to ask, is told when it is
//! its turn, and then says what; the password goes back to it encrypted.

mod line;
mod prompt;
mod said;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ashpd::zbus::{
    self, Connection,
    export::ordered_stream::OrderedStreamExt as _,
    fdo::{self, DBusProxy},
    interface,
    message::Header,
    object_server::ResponseDispatchNotifier,
    wire::OwnedObjectPath,
};
use derisk_dialogs::Answer;

use crate::{dialogs::Dialogs, options::Options};
use line::{Caller, Line};
use prompt::Kind;
use said::Said;

/// `org.gnome.keyring.internal.Prompter`, one dialog at a time.
#[derive(Clone)]
pub struct Prompter {
    connection: Connection,
    dialogs: Dialogs,
    line: Arc<Mutex<Line>>,
}

#[interface(name = "org.gnome.keyring.internal.Prompter", crate = "ashpd::zbus")]
impl Prompter {
    fn begin_prompting(
        &self,
        #[zbus(header)] header: Header<'_>,
        callback: OwnedObjectPath,
    ) -> fdo::Result<ResponseDispatchNotifier<()>> {
        let caller = Caller::try_from((header, callback))?;
        if !self.line().join(caller) {
            return Err(fdo::Error::Failed("it prompts already".into()));
        }
        Ok(self.then(Self::advance(self.clone())))
    }

    fn perform_prompt(
        &self,
        #[zbus(header)] header: Header<'_>,
        callback: OwnedObjectPath,
        kind: &str,
        properties: Options,
        exchange: &str,
    ) -> fdo::Result<ResponseDispatchNotifier<()>> {
        let caller = Caller::try_from((header, callback))?;
        let wrong = |why: &str| fdo::Error::InvalidArgs(why.to_owned());
        let kind = Kind::named(kind).ok_or_else(|| wrong("no such prompt"))?;
        let question = {
            let mut line = self.line();
            let turn = line.turn(&caller).filter(|turn| !turn.is_asking());
            let turn = turn.ok_or_else(|| fdo::Error::Failed("it is not its turn".into()))?;
            let heard = turn.exchange().hear(exchange);
            heard.map_err(|error| wrong(&error.to_string()))?;
            turn.prompt().change(properties);
            turn.ask(true);
            turn.prompt().question(kind)
        };
        let prompter = self.clone();
        Ok(self.then(async move {
            let window = prompter.dialogs.expect(&caller.token());
            let answer = window.ask::<_, Answer>("ask", &question, &[]).await;
            let answer = answer.unwrap_or_else(|error| {
                tracing::warn!("cannot ask for a password: {error}");
                None
            });
            prompter.answer(&caller, kind, answer).await;
        }))
    }

    fn stop_prompting(
        &self,
        #[zbus(header)] header: Header<'_>,
        callback: OwnedObjectPath,
    ) -> fdo::Result<ResponseDispatchNotifier<()>> {
        let caller = Caller::try_from((header, callback))?;
        let left = self.leave(|waiting| *waiting == caller);
        let prompter = self.clone();
        Ok(self.then(async move {
            if left {
                // It may not wait for this.
                let _ = caller.call(&prompter.connection, "PromptDone", &()).await;
            }
            prompter.advance().await;
        }))
    }
}

impl Prompter {
    /// The name gcr looks for.
    const fn name() -> &'static str {
        "org.gnome.keyring.SystemPrompter"
    }

    /// Serves it on `connection`, asking in `dialogs`.
    ///
    /// # Errors
    /// When the bus is gone, or somebody else has the name.
    pub async fn serve(connection: &Connection, dialogs: &Dialogs) -> zbus::Result<()> {
        let prompter = Self {
            connection: connection.clone(),
            dialogs: dialogs.clone(),
            line: Arc::default(),
        };
        let server = connection.object_server();
        let path = "/org/gnome/keyring/Prompter";
        server.at(path, prompter.clone()).await?;
        let bus = DBusProxy::new(connection).await?;
        let mut owners = bus.receive_name_owner_changed().await?;
        dialogs.start(async move {
            while let Some(changed) = owners.next().await {
                let Ok(change) = changed.args() else { continue };
                if change.new_owner().is_none()
                    && prompter.leave(|caller| change.name() == caller.name())
                {
                    prompter.clone().advance().await;
                }
            }
        });
        connection.request_name(Self::name()).await
    }

    fn line(&self) -> MutexGuard<'_, Line> {
        self.line.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Does `work` once the caller has its reply, which gcr waits for first.
    fn then(
        &self,
        work: impl Future<Output = ()> + Send + 'static,
    ) -> ResponseDispatchNotifier<()> {
        ResponseDispatchNotifier::followed_by((), &self.connection, work)
    }

    /// Takes out everyone that `gone` picks, and their dialog: whether there
    /// was one.
    fn leave(&self, gone: impl Fn(&Caller) -> bool) -> bool {
        let left = self.line().leave(gone);
        for caller in &left {
            self.dialogs.close(&caller.token());
        }
        !left.is_empty()
    }

    /// Tells the next one that it may ask.
    async fn advance(self) {
        loop {
            let Some((caller, exchange)) = self.line().advance() else {
                return;
            };
            if caller.tell(&self.connection, Said::first(exchange)).await {
                return;
            }
            self.leave(|waiting| *waiting == caller);
        }
    }

    /// Hands the person's `answer` to `caller`, if it still waits for it.
    async fn answer(&self, caller: &Caller, kind: Kind, answer: Option<Answer>) {
        let said = {
            let mut line = self.line();
            let Some(turn) = line.turn(caller).filter(|turn| turn.is_asking()) else {
                return;
            };
            turn.ask(false);
            let is_new = turn.prompt().is_new();
            Said::of(turn.exchange(), kind, answer, is_new)
        };
        if !caller.tell(&self.connection, said).await {
            self.leave(|waiting| waiting == caller);
            self.clone().advance().await;
        }
    }
}
