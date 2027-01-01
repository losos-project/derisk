//! What Settings asks, and what it is told.

use std::{io, net::Shutdown, sync::Arc};

use serde_json::json;

use super::{
    super::{
        link::Link,
        packet::{Kind, Packet},
    },
    Desk,
};
use crate::{Answer, Ask};

impl Desk {
    /// Does what Settings asks, and says how everything is then.
    ///
    /// # Errors
    /// When what changes cannot be kept.
    pub fn answer(self: &Arc<Self>, ask: Ask) -> io::Result<Answer> {
        match ask {
            Ask::Phones => {}
            Ask::Turn(on) => self.turn(on)?,
            Ask::Pair(id) => {
                self.book().pair(&id);
                self.call(id);
            }
            Ask::Cancel(id) => {
                let link = self.book().cancel(&id);
                if let Some(link) = link {
                    Self::part(&link);
                }
            }
            Ask::Forget(id) => {
                let link = self.book().forget(&id)?;
                if let Some(link) = link {
                    Self::part(&link);
                }
            }
        }
        let book = self.book();
        Ok(Answer::new(book.on(), book.phones()))
    }

    fn turn(&self, on: bool) -> io::Result<()> {
        let links = self.book().turn(on)?;
        for link in links {
            link.close();
        }
        if !on && let Some(looking) = self.looking().take() {
            // One that has ended already cannot be ended again.
            let _ = looking.shutdown(Shutdown::Both);
        }
        self.changed.notify_all();
        Ok(())
    }

    /// Tells a phone that it is not paired, and hangs up.
    fn part(link: &Link) {
        // One that is gone already finds out the next time.
        let _ = link.send(&Packet::new(Kind::Pair, json!({ "pair": false })));
        link.close();
    }
}
