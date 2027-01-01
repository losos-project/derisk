//! What is heard of the icons for what is so now.

use derisk_bar::Indicator;
use derisk_shell::indicators::Teller;
use tracing::warn;

use crate::Session;

impl Session {
    /// The system's unit says that `indicator` is so now, or that `id` no
    /// longer is.
    pub(super) fn indicated(&mut self, unit: String, id: &str, indicator: Option<Indicator>) {
        let (indicators, unit) = (&mut self.shell.indicators, Teller::Unit(unit));
        let news = match indicator {
            Some(indicator) => indicators.told(unit, indicator),
            None => Ok(indicators.remove(&unit, id)),
        };
        match news {
            Ok(news) => self.redraw |= news,
            Err(error) => warn!("{id}: {error}"),
        }
    }
}
