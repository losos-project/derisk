//! What the running turns say, moved into their chats.

use chrono::Utc;

use super::Agent;
use derisk_agent_core::{
    agent::AgentEvent,
    store::{Entry, Role},
};

impl Agent {
    /// Moves what the running turns said into their chats; whether any did.
    pub(super) fn collect_turns(&mut self) -> bool {
        let mut finished = Vec::new();
        let mut events = Vec::new();
        for (chat_id, turn) in &self.turns {
            while let Ok(event) = turn.events.try_recv() {
                if matches!(event, AgentEvent::Finished { .. }) {
                    finished.push(chat_id.clone());
                }
                events.push((chat_id.clone(), event));
            }
        }
        let changed = !events.is_empty();
        if changed {
            self.scroll_to_end();
        }
        for (chat_id, event) in events {
            self.apply_agent_event(&chat_id, event);
        }
        for chat_id in finished {
            self.turns.remove(&chat_id);
        }
        changed
    }

    fn apply_agent_event(&mut self, chat_id: &str, event: AgentEvent) {
        let event = match event {
            AgentEvent::Started {
                session_id,
                servers,
            } => {
                self.servers.insert(chat_id.to_owned(), servers);
                AgentEvent::Started {
                    session_id,
                    servers: Vec::new(),
                }
            }
            event => event,
        };
        let Some(chat) = self.chat_mut(chat_id) else {
            return;
        };
        match event {
            AgentEvent::Started { session_id, .. } => chat.session_id = Some(session_id),
            AgentEvent::Entry(entry) => chat.entries.push(entry),
            AgentEvent::Finished { error } => {
                if let Some(error) = error {
                    chat.entries.push(Entry {
                        role: Role::Error,
                        text: error,
                        at: Utc::now(),
                    });
                }
            }
        }
        chat.updated = Utc::now();
        let chat = chat.clone();
        let result = self.store.save_chat(&chat);
        self.report(result);
        self.store_modified = self.store.modified();
    }
}
