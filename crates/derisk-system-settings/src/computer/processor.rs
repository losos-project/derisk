//! The processor's name.

/// The processor in `/proc/cpuinfo`.
pub(super) struct Processor;

impl Processor {
    /// Its name and how many threads it runs at once, from `cpuinfo`.
    pub(super) fn read(cpuinfo: &str) -> Option<String> {
        let values = |key: &'static str| {
            cpuinfo.lines().filter_map(move |line| {
                let (name, value) = line.split_once(':')?;
                (name.trim() == key).then(|| value.trim())
            })
        };
        let name = values("model name").find(|name| !name.is_empty())?;
        let threads = values("processor").count();
        Some(format!("{} × {threads}", Self::short(name)))
    }

    /// `name` without trade marks, its speed, and what says again that it is
    /// a processor and how many cores it has.
    fn short(name: &str) -> String {
        let name = name.split('@').next().unwrap_or(name);
        let plain = ["(R)", "(TM)", "(r)", "(tm)"]
            .iter()
            .fold(name.to_owned(), |name, mark| name.replace(mark, " "));
        let mut words: Vec<&str> = plain.split_whitespace().collect();
        while let Some(last) = words.last()
            && words.len() > 1
            && (["CPU", "Processor"].contains(last) || last.ends_with("-Core"))
        {
            words.pop();
        }
        words.join(" ")
    }
}
