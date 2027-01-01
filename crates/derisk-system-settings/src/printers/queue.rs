//! What waits to be printed.

/// A document that is printed or waits for it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Job {
    /// What CUPS's `cancel` takes: the queue and the number, `Office-12`.
    pub id: String,
    /// Whose it is and what it is called. CUPS tells only its owner and
    /// administrators.
    pub known: Option<Document>,
}

/// A document as its owner sees it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Document {
    /// What the program that printed it called it.
    pub title: String,
    /// The user name of who printed it.
    pub owner: String,
}

impl Job {
    /// What CUPS says instead of a name that is not for the one who asks.
    const SECRET: &str = "unknown";

    /// Everything that waits, from `lpstat -o`, which names the queues, and
    /// `lpq -a -l`, which names the documents.
    pub(super) fn read(stat: &str, lpq: &str) -> Vec<Self> {
        stat.lines()
            .filter_map(|line| {
                let mut words = line.split_whitespace();
                let (id, owner) = (words.next()?, words.next()?);
                let (_, number) = id.rsplit_once('-')?;
                let known = (owner != Self::SECRET).then(|| Document {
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
mod tests {
    use super::*;

    const STAT: &str = "Net-ada-1               ada               1024   Fri 01 Jan 2027 09:23:02\n\
                        Net-ada-12              unknown           1024   Fri 01 Jan 2027 09:23:11\n";
    const LPQ: &str = "\n\nada: active                            [job 1 localhost]\n        \
                       Minutes of the meeting                  1024 bytes\n\
                       \n\nunknown: 1st                               [job 12 localhost]\n        \
                       unknown                                 1024 bytes\n";

    #[test]
    fn a_job_has_the_title_lpq_gives_it() {
        let jobs = Job::read(STAT, LPQ);
        assert_eq!(jobs.len(), 2);
        assert_eq!(jobs[0].id, "Net-ada-1");
        let document = jobs[0].known.as_ref().unwrap();
        assert_eq!(
            (&*document.title, &*document.owner),
            ("Minutes of the meeting", "ada")
        );
        assert!(jobs[0].is_for("Net-ada") && !jobs[0].is_for("Net"));
        assert_eq!(jobs[1].number(), "12");
    }

    #[test]
    fn a_job_of_somebody_else_stays_theirs() {
        assert_eq!(Job::read(STAT, LPQ)[1].known, None);
    }

    #[test]
    fn a_job_lpq_does_not_name_goes_by_its_number() {
        let jobs = Job::read(STAT, "no entries\n");
        assert_eq!(jobs[0].known.as_ref().unwrap().title, "Net-ada-1");
        assert_eq!(Job::read("", ""), Vec::new());
    }
}
