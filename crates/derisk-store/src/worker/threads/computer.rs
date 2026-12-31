//! What flatpak said of its setup, for every thread.

use std::sync::{Arc, Mutex, PoisonError};

use derisk_flatpak::Setup;

use crate::{
    flatpak::{Flatpak, Stop},
    unfetched::Unfetched,
};

/// flatpak and its setup, asked once and again after a remote was added.
#[derive(Clone)]
pub(super) struct Computer {
    flatpak: Arc<dyn Flatpak>,
    stop: Stop,
    setup: Arc<Mutex<Option<Arc<Setup>>>>,
}

impl Computer {
    /// One that `stop` ends.
    pub(super) fn new(flatpak: Arc<dyn Flatpak>, stop: Stop) -> Self {
        Self {
            flatpak,
            stop,
            setup: Arc::default(),
        }
    }

    /// How flatpak is set up. The first thread to want it asks, and the
    /// others wait for the answer.
    pub(super) fn setup(&self) -> Result<Arc<Setup>, String> {
        let mut known = self.setup.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(setup) = known.as_ref() {
            return Ok(setup.clone());
        }
        let ask = |args: &[&str]| self.flatpak.run(args, &self.stop, &mut |_| {});
        let setup = Arc::new(Setup::read(ask)?);
        *known = Some(setup.clone());
        Ok(setup)
    }

    /// The same, asked anew.
    pub(super) fn look_again(&self) -> Result<Arc<Setup>, String> {
        *self.setup.lock().unwrap_or_else(PoisonError::into_inner) = None;
        self.setup()
    }

    /// What to tell the person of flatpak's `error`.
    pub(super) fn told(&self, error: String) -> String {
        let setup = self.setup().unwrap_or_default();
        Unfetched::new(error, setup.remotes()).told()
    }
}
