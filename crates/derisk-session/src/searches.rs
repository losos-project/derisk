//! What the palette's slower searches found.

use derisk_services::box_search;
use tracing::debug;

use super::{agent_socket::SHELL, session::Session};

impl Session {
    /// Asks the file index and the LosOS boxes for what is typed in the
    /// palette. Called every frame, so what they find shows the frame after
    /// they answer.
    pub(super) fn poll_searches(&mut self) {
        if let Some(search) = &mut self.file_search
            && let Some(found) = search.poll(self.ui.palette.file_search())
        {
            self.ui.palette.set_file_matches(found);
            self.redraw = true;
        }
        // The boxes' rows come from the `boxes` source. The shell holds it from
        // the start, with no rows until a search finds some, so no agent
        // connection can register rows under it.
        if !self.shell.palette_sources.has(box_search::SOURCE) {
            let _ = self.shell.palette_sources.register(
                box_search::SOURCE.into(),
                box_search::palette("", &[]),
                Some(SHELL),
            );
        }
        if let Some(search) = &mut self.box_search
            && let Some((text, hits)) = search.poll(self.ui.palette.box_search())
        {
            if let Err(e) = self.shell.palette_sources.register(
                box_search::SOURCE.into(),
                box_search::palette(&text, &hits),
                Some(SHELL),
            ) {
                debug!(error = e, "the boxes' rows are not in the palette");
            }
            self.redraw = true;
        }
    }
}
