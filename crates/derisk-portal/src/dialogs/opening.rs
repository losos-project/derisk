//! One window, from the request it is for to the person's answer.

use std::{ffi::OsString, io, process::Stdio};

use derisk_dialogs::{Answer, Line, Question};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    process::{Child, Command},
    sync::{mpsc, oneshot},
};

use super::Dialogs;

/// A window that an app can take back, before it is there too.
#[must_use = "nothing is shown until it is run"]
pub struct Opening {
    dialogs: Dialogs,
    token: String,
    closed: oneshot::Receiver<()>,
    told: mpsc::UnboundedReceiver<Vec<u8>>,
}

impl Opening {
    pub(super) const fn new(
        dialogs: Dialogs,
        token: String,
        closed: oneshot::Receiver<()>,
        told: mpsc::UnboundedReceiver<Vec<u8>>,
    ) -> Self {
        Self {
            dialogs,
            token,
            closed,
            told,
        }
    }

    /// Has the session ask `question`, or a window where none can, as in a
    /// virtual machine. `None` when it was closed without an answer.
    ///
    /// # Errors
    /// When nothing can ask, for that is never a yes.
    pub async fn question(mut self, question: &Question) -> io::Result<Option<Answer>> {
        let Some(session) = self.dialogs.session.clone() else {
            return self.ask("ask", question).await;
        };
        let asked = question.clone();
        let runtime = self.dialogs.runtime.clone();
        let run = runtime.spawn(async move {
            let asked = match session.ask(&asked).await {
                Ok(asked) => asked,
                Err(error) => return Err((error, self)),
            };
            tokio::select! {
                answer = asked.answer() => Ok(answer),
                _ = &mut self.closed => Ok(None),
            }
        });
        match run.await.map_err(io::Error::other)? {
            Ok(answer) => Ok(answer),
            Err((error, this)) => {
                tracing::info!("asking in a window: {error}");
                this.ask("ask", question).await
            }
        }
    }

    /// Has the window `name` ask `question`. `None` when it was closed, by
    /// the person or by the app.
    ///
    /// # Errors
    /// When nothing can ask, for that is never a yes.
    pub async fn ask<Asked: Line, Said: Line>(
        self,
        name: &str,
        question: &Asked,
    ) -> io::Result<Option<Said>> {
        let mut input = question.line()?.into_bytes();
        input.push(b'\n');
        let said = self.show([name], input).await?;
        said.filter(|line| !line.trim().is_empty())
            .map(|line| Said::read(&line).map_err(io::Error::from))
            .transpose()
    }

    /// Runs `derisk-gpui` with `args`, given all its `input`: what it printed,
    /// or `None` when it did not succeed or the app took its request back.
    ///
    /// # Errors
    /// When it cannot be started, or what it prints is not UTF-8.
    pub async fn run(
        mut self,
        args: impl IntoIterator<Item = impl Into<OsString>>,
        input: Vec<u8>,
    ) -> io::Result<Option<String>> {
        // The picker may read to the end, which this lets it reach.
        self.told.close();
        self.show(args, input).await
    }

    async fn show(
        self,
        args: impl IntoIterator<Item = impl Into<OsString>>,
        input: Vec<u8>,
    ) -> io::Result<Option<String>> {
        let program = self.dialogs.program()?;
        let mut command = Command::new(program.path());
        command
            .args(args.into_iter().map(Into::into))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true);
        let runtime = self.dialogs.runtime.clone();
        let run = runtime.spawn(self.until_closed(command, input));
        run.await.map_err(io::Error::other)?
    }

    async fn until_closed(
        mut self,
        mut command: Command,
        input: Vec<u8>,
    ) -> io::Result<Option<String>> {
        let child = command.spawn()?;
        tokio::select! {
            said = Self::finish(child, input, &mut self.told) => said,
            // The window goes down unanswered: dropping it kills it.
            _ = &mut self.closed => Ok(None),
        }
    }

    /// Gives `child` its `input`, and what comes later, until it is done.
    async fn finish(
        mut child: Child,
        input: Vec<u8>,
        told: &mut mpsc::UnboundedReceiver<Vec<u8>>,
    ) -> io::Result<Option<String>> {
        let (stdin, stdout) = (child.stdin.take(), child.stdout.take());
        let tell = async {
            let Some(mut window) = stdin else { return };
            // One that was answered already does not read to the end.
            let mut gone = window.write_all(&input).await.is_err();
            while !gone && let Some(line) = told.recv().await {
                gone = window.write_all(&line).await.is_err();
            }
        };
        let hear = async {
            let mut text = String::new();
            if let Some(mut said) = stdout {
                said.read_to_string(&mut text).await?;
            }
            Ok::<_, io::Error>(text)
        };
        tokio::pin!(hear);
        let text = tokio::select! {
            text = &mut hear => text,
            () = tell => hear.await,
        }?;
        Ok(child.wait().await?.success().then_some(text))
    }
}

impl Drop for Opening {
    fn drop(&mut self) {
        self.dialogs.forget(&self.token);
    }
}
