//! Printing for apps: what the person set, as the app is told, and the
//! document on its way to CUPS or into a file.

mod job;
mod paper;
mod settings;

pub(crate) use job::{Job, Jobs, Place};
pub(crate) use settings::Told;
