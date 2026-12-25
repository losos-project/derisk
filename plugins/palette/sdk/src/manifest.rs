//! Builders for what a plugin says of itself.

use crate::{Category, Hook, Input, Manifest};

impl Manifest {
    /// A manifest for `name`, version 0.1.0, asking for nothing.
    #[must_use]
    pub fn new(name: &str, summary: &str) -> Self {
        Self {
            name: name.to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            summary: summary.to_owned(),
            hooks: Vec::new(),
            inputs: Vec::new(),
            sources: Vec::new(),
            categories: Vec::new(),
            actions: Vec::new(),
        }
    }

    /// Sets the hooks to call.
    #[must_use]
    pub fn hooks(mut self, hooks: &[Hook]) -> Self {
        self.hooks = hooks.to_vec();
        self
    }

    /// Sets the parts of the view to fill.
    #[must_use]
    pub fn inputs(mut self, inputs: &[Input]) -> Self {
        self.inputs = inputs.to_vec();
        self
    }

    /// Sets the registered sources to read.
    #[must_use]
    pub fn sources(mut self, sources: &[&str]) -> Self {
        self.sources = sources.iter().map(|s| (*s).to_owned()).collect();
        self
    }

    /// Sets the categories rows may have.
    #[must_use]
    pub fn categories(mut self, categories: &[Category]) -> Self {
        self.categories = categories.to_vec();
        self
    }

    /// Sets the action kinds rows may run.
    #[must_use]
    pub fn actions(mut self, actions: &[&str]) -> Self {
        self.actions = actions.iter().map(|s| (*s).to_owned()).collect();
        self
    }
}
