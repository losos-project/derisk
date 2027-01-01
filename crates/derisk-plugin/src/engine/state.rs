//! What one call into a plugin may touch, and the imports it answers from
//! there.

use derisk_branding::Branding;
use derisk_words::Words;
use tracing::{debug, error, info, trace, warn};
use wasmtime::{StoreLimits, StoreLimitsBuilder};

use super::{MAX_CORE_INSTANCES, MAX_MEMORIES, MAX_TABLES, MEMORY_BYTES, TABLE_ELEMENTS};
use crate::{
    Interpreter,
    wit::{palette, widget},
};

/// Longest log line a plugin may write; the cut is marked.
const MAX_LOG_BYTES: usize = 4 << 10;
const TRUNCATION_MARK: &str = " ... [truncated]";

/// Everything one call may touch: its limits, its name for the log, and
/// the assistant.
pub struct State {
    plugin: String,
    pub(super) limits: StoreLimits,
    interpreter: Option<Interpreter>,
}

impl State {
    pub(super) fn new(plugin: &str, interpreter: Option<Interpreter>) -> Self {
        Self {
            plugin: plugin.to_owned(),
            limits: StoreLimitsBuilder::new()
                .memory_size(MEMORY_BYTES)
                .table_elements(TABLE_ELEMENTS)
                .instances(MAX_CORE_INSTANCES)
                .memories(MAX_MEMORIES)
                .tables(MAX_TABLES)
                .build(),
            interpreter,
        }
    }
}

impl State {
    /// Writes a plugin's line into derisk's log, tagged with its name.
    fn log(&self, level: tracing::Level, message: String) {
        let message = truncate(message);
        let plugin = self.plugin.as_str();
        match level {
            tracing::Level::ERROR => error!(plugin, "{message}"),
            tracing::Level::WARN => warn!(plugin, "{message}"),
            tracing::Level::INFO => info!(plugin, "{message}"),
            tracing::Level::DEBUG => debug!(plugin, "{message}"),
            tracing::Level::TRACE => trace!(plugin, "{message}"),
        }
    }
}

// `types` declares no functions, but the worlds use it, so the (empty)
// traits still need an implementation.
impl palette::derisk::palette::types::Host for State {}
impl widget::derisk::widget::types::Host for State {}

impl palette::derisk::palette::host::Host for State {
    fn log(&mut self, level: palette::derisk::palette::host::Level, message: String) {
        use palette::derisk::palette::host::Level;
        let level = match level {
            Level::Error => tracing::Level::ERROR,
            Level::Warn => tracing::Level::WARN,
            Level::Info => tracing::Level::INFO,
            Level::Debug => tracing::Level::DEBUG,
            Level::Trace => tracing::Level::TRACE,
        };
        State::log(self, level, message);
    }
}

impl widget::derisk::widget::host::Host for State {
    fn log(&mut self, level: widget::derisk::widget::host::Level, message: String) {
        use widget::derisk::widget::host::Level;
        let level = match level {
            Level::Error => tracing::Level::ERROR,
            Level::Warn => tracing::Level::WARN,
            Level::Info => tracing::Level::INFO,
            Level::Debug => tracing::Level::DEBUG,
            Level::Trace => tracing::Level::TRACE,
        };
        State::log(self, level, message);
    }
}

impl palette::derisk::palette::assistant::Host for State {
    fn interpret(&mut self, text: String) -> Result<Vec<String>, String> {
        // Only a palette runtime is built with an interpreter, and only the
        // palette world imports this.
        match self.interpreter {
            Some(interpret) => interpret(&text),
            None => Err("no assistant here".into()),
        }
    }

    fn name(&mut self) -> String {
        Branding::system().name().to_owned()
    }
}

impl palette::derisk::palette::words::Host for State {
    fn of(&mut self, english: String) -> String {
        Words::known(&english).map_or(english, str::to_owned)
    }
}

impl widget::derisk::widget::words::Host for State {
    fn of(&mut self, english: String) -> String {
        Words::known(&english).map_or(english, str::to_owned)
    }
}

/// Cuts `message` to [`MAX_LOG_BYTES`] on a character boundary.
fn truncate(mut message: String) -> String {
    if message.len() <= MAX_LOG_BYTES {
        return message;
    }
    let mut cut = MAX_LOG_BYTES;
    while !message.is_char_boundary(cut) {
        cut -= 1;
    }
    message.truncate(cut);
    message.push_str(TRUNCATION_MARK);
    message
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_log_lines_are_cut_on_a_character_boundary() {
        let line = truncate("é".repeat(MAX_LOG_BYTES));
        assert!(line.ends_with(TRUNCATION_MARK));
        assert!(line.len() <= MAX_LOG_BYTES + TRUNCATION_MARK.len());
    }
}
