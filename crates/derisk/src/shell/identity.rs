//! Which app a window is: what its client says, or what its sandbox knows.

use mcsapi::WindowId;

use super::{Error, Shell};
use crate::{action::Effect, conversation::StepStatus};

/// Whose word a window's app ID is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum NamedBy {
    /// The client's own, which may be any app's.
    Client,
    /// Its sandbox's, which the client cannot change.
    Sandbox,
}

impl Shell {
    /// [`Shell::insert_window`] for a window whose app ID is known to be
    /// right: actions an agent queued after launching `app_id` are applied
    /// now.
    pub fn map_window(&mut self, app_id: &str, title: &str) -> (WindowId, Vec<Effect>) {
        let window = self.insert_window(app_id, title);
        (window, self.window_identified(window))
    }

    /// Applies the actions an agent queued for a new window's app, now that
    /// it is settled which app that is.
    pub fn window_identified(&mut self, window: WindowId) -> Vec<Effect> {
        let Some(info) = self.windows.get(&window) else {
            return Vec::new();
        };
        let app = info.app_id.clone();
        self.apply_pending(&app)
    }

    /// Names a window's app by what its sandbox calls it; what its client
    /// calls itself, which could be any app, is ignored from then on.
    ///
    /// # Errors
    /// There is no such window.
    pub fn set_sandbox_app(&mut self, window: WindowId, app: &str) -> Result<(), Error> {
        let info = self.info_mut(window)?;
        app.clone_into(&mut info.app_id);
        info.named_by = NamedBy::Sandbox;
        Ok(())
    }

    /// Whether a window came from an app's sandbox
    /// ([`Shell::set_sandbox_app`]).
    #[must_use]
    pub fn is_sandboxed(&self, window: WindowId) -> bool {
        self.windows
            .get(&window)
            .is_some_and(|info| info.named_by == NamedBy::Sandbox)
    }

    /// Updates a window's app ID, for toolkits that set it after mapping
    /// (GPUI), and applies actions an agent queued for that app. A window
    /// its sandbox named keeps that name.
    pub fn set_app_id(&mut self, window: WindowId, app_id: &str) -> Result<Vec<Effect>, Error> {
        let info = self.info_mut(window)?;
        if info.app_id == app_id || info.named_by == NamedBy::Sandbox {
            return Ok(Vec::new());
        }
        app_id.clone_into(&mut info.app_id);
        Ok(self.apply_pending(app_id))
    }

    /// Carries on with a request that was waiting for `app_id`'s window:
    /// the launch's own step is done now that its window is here, and the
    /// steps after it run (and may wait again, for the next launch).
    fn apply_pending(&mut self, app_id: &str) -> Vec<Effect> {
        let key = app_id.to_lowercase();
        let Some(i) = self
            .pending
            .iter()
            .position(|p| p.app == key || key.contains(p.app.as_str()))
        else {
            return Vec::new();
        };
        let pending = self.pending.remove(i);
        if let Some(step) = pending.launch {
            self.conversation.set(step, StepStatus::Done);
        }
        self.run_deferred(pending.rest).effects
    }
}
