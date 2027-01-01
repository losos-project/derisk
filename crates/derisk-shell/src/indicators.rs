//! The icons in the top bar for what is so now, such as an update that
//! downloads, and who tells of each.

use derisk_bar::Indicator;

/// Who tells of an indicator. Of two that tell of the same one, the first in
/// this order counts.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Teller {
    /// A unit of the system, by its name.
    Unit(String),
    /// A program on the agent socket, by its connection.
    Connection(u64),
    /// A headless agent, which has no connection.
    Agent,
}

/// What each [`Teller`] tells of, the oldest first: what is there stays in
/// its place when something else comes.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Indicators(Vec<(Teller, Indicator)>);

impl Indicators {
    /// How many there can be, so that a program cannot fill the bar.
    const MOST: usize = 16;

    /// Takes in what `teller` says `indicator` is now. Returns whether that
    /// is news.
    ///
    /// # Errors
    ///
    /// When there are too many already.
    pub fn told(&mut self, teller: Teller, indicator: Indicator) -> Result<bool, String> {
        let room = self.0.len() < Self::MOST;
        let mut all = self.0.iter_mut();
        match all.find(|(by, known)| *by == teller && known.id == indicator.id) {
            Some((_, known)) if *known == indicator => return Ok(false),
            Some((_, known)) => *known = indicator,
            None if room => self.0.push((teller, indicator)),
            None => return Err(format!("there are {} indicators already", Self::MOST)),
        }
        Ok(true)
    }

    /// Takes away what `teller` told of as `id`. Returns whether it did.
    pub fn remove(&mut self, teller: &Teller, id: &str) -> bool {
        self.keep(|by, told| by != teller || told.id != id)
    }

    /// Takes away all that `teller` told of. Returns whether that was any.
    pub fn disown(&mut self, teller: &Teller) -> bool {
        self.keep(|by, _| by != teller)
    }

    fn keep(&mut self, stays: impl Fn(&Teller, &Indicator) -> bool) -> bool {
        let before = self.0.len();
        self.0.retain(|(by, indicator)| stays(by, indicator));
        self.0.len() != before
    }

    /// What is so now, each once.
    pub fn shown(&self) -> impl Iterator<Item = &Indicator> {
        let ids = self.0.iter().enumerate().filter(|(at, (_, told))| {
            let before = &self.0[..*at];
            before.iter().all(|(_, earlier)| earlier.id != told.id)
        });
        ids.filter_map(|(_, (_, told))| self.get(&told.id))
    }

    /// The one named `id`.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Indicator> {
        let all = self.0.iter().filter(|(_, told)| told.id == id);
        all.min_by_key(|(by, _)| by).map(|(_, told)| told)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(id: &str, percent: u8) -> Indicator {
        Indicator {
            id: id.into(),
            label: id.into(),
            svg: String::new(),
            percent: Some(percent),
            opens: None,
        }
    }

    #[test]
    fn each_shows_once_in_its_place_while_anyone_tells_of_it() {
        let mut indicators = Indicators::default();
        let (unit, store) = (Teller::Unit("a.service".into()), Teller::Connection(3));
        let told = |all: &mut Indicators, teller: &Teller, id, percent| {
            all.told(teller.clone(), named(id, percent)).unwrap()
        };
        assert!(told(&mut indicators, &store, "apps", 20));
        assert!(!told(&mut indicators, &store, "apps", 20));
        assert!(told(&mut indicators, &unit, "system", 5));
        assert!(told(&mut indicators, &unit, "apps", 60));
        let shown = |all: &Indicators| all.shown().cloned().collect::<Vec<_>>();
        assert_eq!(shown(&indicators), [named("apps", 60), named("system", 5)]);

        assert!(indicators.remove(&unit, "apps"));
        assert!(!indicators.remove(&unit, "apps"));
        assert_eq!(shown(&indicators), [named("apps", 20), named("system", 5)]);
        assert!(indicators.disown(&store));
        assert_eq!(shown(&indicators), [named("system", 5)]);
    }

    #[test]
    fn nobody_fills_the_bar() {
        let mut indicators = Indicators::default();
        for id in 0..Indicators::MOST {
            let told = indicators.told(Teller::Agent, named(&id.to_string(), 0));
            assert_eq!(told, Ok(true));
        }
        assert!(indicators.told(Teller::Agent, named("more", 0)).is_err());
        assert_eq!(indicators.told(Teller::Agent, named("0", 1)), Ok(true));
    }
}
