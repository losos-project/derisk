//! derisk's own windows, which this service, having none, runs as processes
//! of `derisk-gpui`: which are open, and taking one down when an app takes
//! its request back.

mod opening;
mod program;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use derisk_dialogs::{Answer, Question};
use tokio::{
    runtime::Handle,
    sync::{mpsc, oneshot},
};

pub use opening::Opening;
pub use program::Program;

/// How an open window is reached.
struct Reach {
    close: oneshot::Sender<()>,
    tell: mpsc::UnboundedSender<Vec<u8>>,
}

/// The windows that are open, by the request each is for.
#[derive(Clone)]
pub struct Dialogs {
    open: Arc<Mutex<HashMap<String, Reach>>>,
    /// What the processes run on. The bus calls a portal from elsewhere.
    runtime: Handle,
    /// What draws them, if not what is installed.
    program: Option<Program>,
}

impl Dialogs {
    /// None so far, each of them to run on `runtime`.
    #[must_use]
    pub fn new(runtime: Handle) -> Self {
        Self {
            open: Arc::default(),
            runtime,
            program: None,
        }
    }

    /// The same, drawn by `program`.
    #[must_use]
    pub fn drawn_by(mut self, program: Program) -> Self {
        self.program = Some(program);
        self
    }

    /// What draws them.
    ///
    /// # Errors
    /// When nothing does.
    pub fn program(&self) -> std::io::Result<Program> {
        self.program.clone().map_or_else(Program::find, Ok)
    }

    fn open(&self) -> MutexGuard<'_, HashMap<String, Reach>> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Makes room for the window of the request `token`, which can be closed
    /// from here on.
    pub fn expect(&self, token: &str) -> Opening {
        let (close, closed) = oneshot::channel();
        let (tell, told) = mpsc::unbounded_channel();
        self.open().insert(token.to_owned(), Reach { close, tell });
        Opening::new(self.clone(), token.to_owned(), closed, told)
    }

    /// Asks the person `question` for the request `token`: whether they said
    /// yes.
    ///
    /// # Errors
    /// When nothing can ask, for that is never a yes.
    pub async fn grants(&self, token: &str, question: &Question) -> std::io::Result<bool> {
        let answer = self.expect(token).ask::<_, Answer>("ask", question, &[]);
        Ok(answer.await?.is_some_and(|answer| answer.is_yes()))
    }

    /// Takes down the window of the request `token`, unanswered, if there is
    /// one.
    pub fn close(&self, token: &str) {
        if let Some(window) = self.open().remove(token) {
            // It may have been answered just now.
            let _ = window.close.send(());
        }
    }

    /// Has the window of the request `token` show `question` in place of what
    /// it asked.
    pub fn tell(&self, token: &str, question: &impl derisk_dialogs::Line) {
        let Ok(line) = question.line() else { return };
        if let Some(window) = self.open().get(token) {
            let _ = window.tell.send(format!("{line}\n").into_bytes());
        }
    }

    /// Waits for `work` of a program's, which has to be done where programs
    /// can run.
    pub(crate) async fn on_runtime<Output: Default + Send + 'static>(
        &self,
        work: impl Future<Output = Output> + Send + 'static,
    ) -> Output {
        self.runtime.spawn(work).await.unwrap_or_default()
    }

    /// Starts `work` where programs can run, and goes on.
    pub(crate) fn start(&self, work: impl Future<Output = ()> + Send + 'static) {
        self.runtime.spawn(work);
    }

    fn forget(&self, token: &str) {
        self.open().remove(token);
    }
}
