//! The loaded plugins of one kind, and asking them all at once.

use std::fmt;

use miette::{Result, miette};
use tracing::{info, warn};

use crate::{
    Kind,
    engine::Runtime,
    plugin::{Origin, Plugin, load},
};

/// The loaded plugins of one kind, and the engine they run in.
pub struct Plugins<K: Kind> {
    pub(crate) runtime: Runtime<K>,
    plugins: Vec<Plugin<K>>,
}

impl<K: Kind> fmt::Debug for Plugins<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(&self.plugins).finish()
    }
}

impl<K: Kind> Plugins<K> {
    /// The bundled plugins of kind `K`, compiled in parallel, in `runtime`.
    pub(crate) fn with_bundled(runtime: Runtime<K>) -> Result<Self> {
        let compiled = parallel(K::BUNDLED, |&(name, bytes)| {
            load(&runtime, name, bytes, Origin::Bundled)
        });
        let plugins = compiled.into_iter().collect::<Result<Vec<_>>>()?;
        Ok(Self { runtime, plugins })
    }

    /// The loaded plugins, in the order they are asked.
    pub fn iter(&self) -> impl Iterator<Item = &Plugin<K>> {
        self.plugins.iter()
    }

    /// How many are loaded.
    #[must_use]
    pub fn len(&self) -> usize {
        self.plugins.len()
    }

    /// Whether none are.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.plugins.is_empty()
    }

    /// Whether a plugin named `name` is loaded.
    #[must_use]
    pub fn has(&self, name: &str) -> bool {
        self.plugins.iter().any(|p| p.name() == name)
    }

    /// Compiles `bytes`, asks for its manifest and adds it after the others.
    pub(crate) fn add(&mut self, bytes: &[u8], origin: Origin) -> Result<()> {
        let label = origin.to_string();
        let plugin = load(&self.runtime, &label, bytes, origin)?;
        if self.has(plugin.name()) {
            return Err(miette!(
                "a {} named {:?} is already loaded",
                K::NOUN,
                plugin.name()
            ));
        }
        info!(plugin = plugin.name(), origin = %plugin.origin, "loaded {}", K::NOUN);
        self.plugins.push(plugin);
        Ok(())
    }

    /// Runs `ask` for each plugin `which` picks, on scoped threads, and
    /// returns the answers by plugin index. A plugin that fails is logged
    /// and answers `T::default()`.
    pub fn each<T: Default + Send>(
        &self,
        which: impl Fn(usize, &Plugin<K>) -> bool,
        ask: impl Fn(&Plugin<K>) -> Result<T> + Sync,
    ) -> Vec<(usize, T)> {
        let picked: Vec<(usize, &Plugin<K>)> = self
            .plugins
            .iter()
            .enumerate()
            .filter(|&(i, p)| which(i, p))
            .collect();
        parallel(&picked, |&(index, plugin)| {
            let answer = ask(plugin).unwrap_or_else(|error| {
                warn!(
                    plugin = plugin.name(),
                    "{} failed: {}",
                    K::NOUN,
                    reasons(&error)
                );
                T::default()
            });
            (index, answer)
        })
    }
}

/// Runs `work` over `items` on one scoped thread each, collecting over a
/// bounded channel, and returns the results in the order of `items`.
fn parallel<I: Sync, T: Send>(items: &[I], work: impl Fn(&I) -> T + Sync) -> Vec<T> {
    if items.len() <= 1 {
        return items.iter().map(&work).collect();
    }
    let (tx, rx) = crossbeam_channel::bounded(items.len());
    std::thread::scope(|scope| {
        for (index, item) in items.iter().enumerate() {
            let tx = tx.clone();
            let work = &work;
            scope.spawn(move || {
                // The channel holds every result, so this never blocks, and
                // the receiver outlives the scope, so it cannot fail.
                let _ = tx.send((index, work(item)));
            });
        }
    });
    drop(tx);
    let mut results: Vec<(usize, T)> = rx.into_iter().collect();
    results.sort_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, result)| result).collect()
}

/// A report and everything it wraps on one line, for a log that has no
/// room for miette's graphical report.
pub(crate) fn reasons(report: &miette::Report) -> String {
    report
        .chain()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(": ")
}
