//! What waits to be printed.

/// A document that is printed or waits for it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Job {
    /// What CUPS's `cancel` takes: the queue and the number, `Office-12`.
    id: String,
    /// Whose it is and what it is called. CUPS tells only its owner and
    /// administrators.
    known: Option<Document>,
}

/// A document as its owner sees it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Document {
    /// What the program that printed it called it.
    title: String,
    /// The user name of who printed it.
    owner: String,
}

impl Document {
    /// What the program that printed it called it.
    #[must_use]
    pub const fn title(&self) -> &str {
        self.title.as_str()
    }

    /// The user name of who printed it.
    #[must_use]
    pub const fn owner(&self) -> &str {
        self.owner.as_str()
    }
}

impl Job {
    /// What CUPS's `cancel` takes: the queue and the number.
    #[must_use]
    pub const fn id(&self) -> &str {
        self.id.as_str()
    }

    /// Whose it is and what it is called, if CUPS tells.
    #[must_use]
    pub const fn known(&self) -> Option<&Document> {
        self.known.as_ref()
    }

    /// Everything that waits, from `lpstat -o`, which names the queues, and
    /// `lpq -a -l`, which names the documents.
    pub(super) fn read(stat: &str, lpq: &str) -> Vec<Self> {
        stat.lines()
            .filter_map(|line| {
                let mut words = line.split_whitespace();
                let (id, owner) = (words.next()?, words.next()?);
                let (_, number) = id.rsplit_once('-')?;
                // "unknown" stands for a name that is not for the one who asks.
                let known = (owner != "unknown").then(|| Document {
                    title: Self::title(number, lpq).unwrap_or(id).to_owned(),
                    owner: owner.to_owned(),
                });
                Some(Self {
                    id: id.to_owned(),
                    known,
                })
            })
            .collect()
    }

    /// The title `lpq -l` prints of job `number`: on the line after the one
    /// that ends in the number, before the size, and cut at 39 bytes.
    fn title<'a>(number: &str, lpq: &'a str) -> Option<&'a str> {
        let heading = format!("[job {number} localhost]");
        let mut lines = lpq.lines();
        lines.find(|line| line.trim_end().ends_with(&heading))?;
        let (title, _) = lines
            .next()?
            .trim()
            .strip_suffix(" bytes")?
            .rsplit_once(' ')?;
        let title = title
            .trim_end()
            .trim_end_matches(char::REPLACEMENT_CHARACTER);
        (!title.is_empty()).then_some(title)
    }

    /// Its number, which no other job has.
    pub(super) fn number(&self) -> &str {
        self.id.rsplit_once('-').map_or("", |(_, number)| number)
    }

    /// Whether the person at this computer printed it.
    #[must_use]
    pub fn mine(&self) -> bool {
        let me = std::env::var("USER").unwrap_or_default();
        self.known.as_ref().is_some_and(|known| known.owner == me)
    }

    /// Whether it waits for the printer of `queue`.
    #[must_use]
    pub fn is_for(&self, queue: &str) -> bool {
        self.id.rsplit_once('-').is_some_and(|(of, _)| of == queue)
    }
}

#[cfg(test)]
mod tests;
