//! The icon theme's own pictures of apps, Papirus's unless the person set
//! another, and which app in the store each of them is of.
//!
//! The theme names its files after Linux apps. An app of another system can
//! have such a name and be another program, so its maker has to fit as well.

mod known;
mod maker;

use std::{collections::HashMap, path::PathBuf};

use crate::{App, Platform};
pub use known::Known;

/// The icon theme's pictures of apps, by name.
#[derive(Clone, Debug, Default)]
pub struct Themed {
    drawn: HashMap<String, Drawn>,
}

#[derive(Clone, Debug)]
struct Drawn {
    path: PathBuf,
    /// The name of the file that this one links to.
    of: String,
}

impl Themed {
    /// How the pictures' names start among those the window asks for.
    const PREFIX: &str = "theme:";

    /// The theme with `icons` in it, each a name and its file. The first of
    /// a name counts.
    pub fn new(icons: impl IntoIterator<Item = (String, PathBuf)>) -> Self {
        let mut drawn = HashMap::new();
        for (name, path) in icons {
            drawn.entry(name.to_lowercase()).or_insert_with(|| {
                let whole = derisk_sys::fs::canonicalize(&path);
                let of = whole.unwrap_or_else(|_| path.clone());
                let of = of.file_stem().unwrap_or_default().to_string_lossy();
                Drawn {
                    of: of.to_lowercase(),
                    path,
                }
            });
        }
        Self { drawn }
    }

    /// The file of the picture that the window knows as `picture`.
    #[must_use]
    pub fn file(&self, picture: &str) -> Option<&PathBuf> {
        let name = picture.strip_prefix(Self::PREFIX)?;
        self.drawn.get(name).map(|drawn| &drawn.path)
    }

    /// The name the window asks for `app`'s picture by, when the theme has
    /// one. `known` is what tells two apps with the same name apart.
    #[must_use]
    pub fn picture(&self, app: &App, known: &Known) -> Option<String> {
        let id = app.id().to_lowercase();
        let name = if app.offer().is_none() && self.drawn.contains_key(&id) {
            id
        } else if app.offer().is_none() && !app.component.is_app() {
            // An installed app that no catalogue has brings its own.
            return None;
        } else {
            let name = self.named(&app.component.name)?;
            self.is_of(app, &name, known).then_some(name)?
        };
        Some(format!("{}{name}", Self::PREFIX))
    }

    /// The picture's name for an app called `name`.
    fn named(&self, name: &str) -> Option<String> {
        [name, Known::short(name)].into_iter().find_map(|name| {
            let words: Vec<String> = name
                .to_lowercase()
                .split(|c: char| !c.is_alphanumeric() && c != '.' && c != '+')
                .filter(|word| !word.is_empty())
                .map(str::to_owned)
                .collect();
            let whole = words.concat();
            // Papirus has "0 A.D." as `0ad`.
            [words.join("-"), whole.replace('.', ""), whole]
                .into_iter()
                .find(|name| self.drawn.contains_key(name))
        })
    }

    fn is_of(&self, app: &App, name: &str, known: &Known) -> bool {
        let Some(offer) = app.offer() else {
            return known.is_only(app);
        };
        // The theme is one of desktop apps, so a desktop app with the name
        // is mostly the one. A word like "Notes" is no app's name.
        let desktop = matches!(offer.source.platform(), Platform::Windows | Platform::MacOs);
        let its_makers = Known::is_its_makers(app);
        match known.is_on_linux(app) {
            Some(same) => same || desktop && its_makers,
            None => its_makers || desktop && known.is_only(app) && !self.is_generic(name),
        }
    }

    /// Whether the picture is of a kind of app, or of an app with another
    /// name.
    fn is_generic(&self, name: &str) -> bool {
        let (name, of) = (Known::flat(name), self.drawn.get(name));
        let of = of.map(|drawn| Known::flat(&drawn.of)).unwrap_or_default();
        !(of.starts_with(&name) || of.ends_with(&name) && of.starts_with("com"))
    }
}
