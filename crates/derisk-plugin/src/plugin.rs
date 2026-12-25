//! One loaded plugin: its manifest, its code and how it got in, and the
//! checks on its name and its actions.

use std::{fmt, path::PathBuf};

use miette::{Result, WrapErr as _, miette};
use serde_json::Value;
use tracing::debug;
use wasmtime::component::Component;

use crate::{Kind, engine::Runtime};

/// How a plugin got in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    /// Built into derisk.
    Bundled,
    /// From a system directory only root can write.
    System(PathBuf),
    /// Installed by the person, with a signature from a trusted key.
    Signed(PathBuf),
}

impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bundled => f.write_str("bundled"),
            Self::System(path) => write!(f, "system, {}", path.display()),
            Self::Signed(path) => write!(f, "signed, {}", path.display()),
        }
    }
}

/// One loaded plugin.
pub struct Plugin<K: Kind> {
    pub(crate) manifest: K::Manifest,
    pub(crate) component: Component,
    pub(crate) origin: Origin,
}

impl<K: Kind> fmt::Debug for Plugin<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Plugin")
            .field("manifest", &self.manifest)
            .field("origin", &self.origin)
            .finish_non_exhaustive()
    }
}

impl<K: Kind> Plugin<K> {
    /// What the plugin says it is and may do.
    pub fn manifest(&self) -> &K::Manifest {
        &self.manifest
    }

    /// Its name.
    pub fn name(&self) -> &str {
        K::name(&self.manifest)
    }

    /// How it got in.
    pub fn origin(&self) -> &Origin {
        &self.origin
    }
}

/// Compiles one plugin and checks its name.
pub(crate) fn load<K: Kind>(
    runtime: &Runtime<K>,
    label: &str,
    bytes: &[u8],
    origin: Origin,
) -> Result<Plugin<K>> {
    let component = runtime
        .compile(bytes)
        .wrap_err_with(|| format!("cannot compile the {} {label}", K::NOUN))?;
    let manifest = runtime.enter(label, &component, |b, store| K::describe(b, store))?;
    let name = K::name(&manifest);
    if !valid_name(name) {
        return Err(miette!(
            "the {} {label} calls itself {name:?}; a name is 1-32 characters of a-z, 0-9 \
             and -",
            K::NOUN,
        ));
    }
    debug!(plugin = name, ?manifest, "{} manifest", K::NOUN);
    Ok(Plugin {
        manifest,
        component,
        origin,
    })
}

/// The `action` tag of each of `actions` when every one is a JSON object
/// whose tag `allowed` lists; otherwise why not.
pub(crate) fn check_actions<'a>(
    actions: impl IntoIterator<Item = &'a String>,
    allowed: &[String],
) -> std::result::Result<(), String> {
    for action in actions {
        let kind = serde_json::from_str::<Value>(action)
            .ok()
            .and_then(|v| v.get("action")?.as_str().map(str::to_owned))
            .ok_or_else(|| format!("{action:?} is not an action"))?;
        if !allowed.contains(&kind) {
            return Err(format!("action {kind:?} is not in its manifest"));
        }
    }
    Ok(())
}

fn valid_name(name: &str) -> bool {
    (1..=32).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_short_and_plain() {
        assert!(valid_name("apps"));
        assert!(valid_name("my-plugin-2"));
        assert!(!valid_name(""));
        assert!(!valid_name("Apps"));
        assert!(!valid_name("a/b"));
        assert!(!valid_name(&"a".repeat(33)));
    }

    #[test]
    fn actions_must_be_tagged_objects_the_manifest_lists() {
        let allowed = ["launch".to_owned()];
        let launch = r#"{"action":"launch","app":"files"}"#.to_owned();
        let lock = r#"{"action":"session","op":"lock"}"#.to_owned();
        assert!(check_actions([&launch], &allowed).is_ok());
        assert!(check_actions([&lock], &allowed).is_err());
        assert!(check_actions([&"launch".to_owned()], &allowed).is_err());
    }
}
