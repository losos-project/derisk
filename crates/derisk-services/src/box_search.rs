//! What is in the files of the person's LosOS boxes, for the command
//! palette: the typed text goes to `losos-boxes search` on a thread of its
//! own, and the rows it prints are published as the `boxes` source, which
//! the bundled `boxes` plugin turns into palette rows.
//!
//! `losos-boxes` and `losos`, the boxes' client with its tokens, are LosOS
//! Desktop's (`docs/losos-boxes.md` there, "In the command palette"). They
//! live in the LosOS boxes machine, the machine made from the
//! [`machine::TEMPLATE`] template, and not on the host: the search runs there
//! through the guest agent, as [`machine::IN_MACHINE`], and only while the machine
//! runs. Anywhere else there is no box to search, and nothing is asked. Nor
//! is anything searched for a person polkit would ask for an administrator's
//! password first, since running a program in a machine takes one.
//!
//! A search takes a second or two, a box's round trip and its own search,
//! so only one is under way at a time, and the text typed meanwhile is
//! asked next.

mod machine;

use crossbeam_channel::{Receiver, Sender, TrySendError, bounded};
use serde_json::{Value, json};
use tracing::{debug, warn};

use machine::BoxesMachine;

/// The palette source the bundled `boxes` plugin reads; only the shell
/// registers it.
pub const SOURCE: &str = "boxes";

/// Fewer characters than this find too much to be worth a box's search,
/// as the box's own palette has it.
pub const MIN_CHARS: usize = 3;

/// The registration for `text`'s `hits`: the plugin shows the hits only
/// while the palette's text is still the one they answer.
#[must_use]
pub fn palette(text: &str, hits: Vec<Value>) -> Value {
    json!({"text": text, "hits": hits})
}

/// The searching thread, and what was last asked of it.
#[derive(Debug)]
pub struct BoxSearch {
    queries: Sender<String>,
    found: Receiver<(String, Vec<Value>)>,
    asked: Option<String>,
}

impl BoxSearch {
    /// Starts the searching thread. It ends when this is dropped.
    pub fn start() -> Option<Self> {
        let (queries, queries_rx) = bounded(1);
        let (found_tx, found) = bounded(1);
        let spawned = std::thread::Builder::new()
            .name("derisk-box-search".into())
            .spawn(move || search(&queries_rx, &found_tx));
        if let Err(e) = spawned {
            warn!(error = %e, "the palette cannot search the LosOS boxes");
            return None;
        }
        Some(Self {
            queries,
            found,
            asked: None,
        })
    }

    /// Asks for `text` unless it was the last thing asked or is shorter
    /// than [`MIN_CHARS`], and returns what an earlier ask found, with the
    /// text it answers, once it has. `None` asks for nothing and forgets
    /// the last ask, for when the palette closes.
    pub fn poll(&mut self, text: Option<&str>) -> Option<(String, Vec<Value>)> {
        match text {
            Some(text)
                if self.asked.as_deref() != Some(text) && text.chars().count() >= MIN_CHARS =>
            {
                match self.queries.try_send(text.to_owned()) {
                    Ok(()) => self.asked = Some(text.to_owned()),
                    // Still searching for the last one: asked next frame.
                    Err(TrySendError::Full(_)) => {}
                    Err(TrySendError::Disconnected(_)) => return None,
                }
            }
            Some(_) => {}
            None => self.asked = None,
        }
        self.found.try_recv().ok()
    }
}

/// The searching thread: one search at a time.
fn search(queries: &Receiver<String>, found: &Sender<(String, Vec<Value>)>) {
    let mut boxes = BoxesMachine::default();
    for text in queries {
        let hits = boxes.search(&text).unwrap_or_else(|e| {
            debug!(error = %e, "the LosOS boxes were not searched");
            Vec::new()
        });
        if found.send((text, hits)).is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_text_is_not_asked() {
        let mut search = BoxSearch::start().unwrap();
        assert_eq!(search.poll(Some("ab")), None);
        assert_eq!(search.asked, None);
    }
}
