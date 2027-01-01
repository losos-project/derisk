//! Which layout a language is typed in, before anyone picks one.

use derisk_install::locale::Region;
use xkbcommon::xkb::{CONTEXT_NO_FLAGS, Context};

use super::{Layout, keys::Keys};

/// Finds a language's layout among those installed.
pub struct Usual<'a> {
    layouts: &'a [Layout],
    context: Context,
}

impl<'a> Usual<'a> {
    /// The layout for a language that has none of its own to type Latin
    /// letters in, and for when the language is not known: xkbcommon's
    /// default too.
    const FALLBACK: &'static str = "us";

    /// Looks among `layouts`.
    #[must_use]
    pub fn among(layouts: &'a [Layout]) -> Self {
        Self {
            layouts,
            context: Context::new(CONTEXT_NO_FLAGS),
        }
    }

    /// The index of the layout `region` types in. Where that is a QWERTZ one,
    /// the language's QWERTY layout most like it, if there is one. Where it
    /// cannot type a user name, such as Greek, the US one.
    #[must_use]
    pub fn of(&self, region: &Region) -> Option<usize> {
        self.own(region).or_else(|| self.fallback())
    }

    fn fallback(&self) -> Option<usize> {
        self.layouts
            .iter()
            .position(|l| l.name == Self::FALLBACK && l.variant.is_empty())
    }

    /// The layouts someone in `region` who picked `picked` types in: that one
    /// and the US one, or the region's own where `picked` cannot type it. One
    /// with Latin letters goes first, as passwords are typed in it.
    #[must_use]
    pub fn typed(&self, region: &Region, picked: &'a Layout) -> Vec<&'a Layout> {
        let latin = |layout| Keys::of(&self.context, layout).is_some_and(|keys| keys.latin());
        let fallback = self.fallback().map(|i| &self.layouts[i]);
        if !latin(picked) {
            return fallback.into_iter().chain([picked]).collect();
        }
        let own = self.national(region).map(|i| &self.layouts[i]);
        let english = picked.languages.iter().any(|language| language == "eng");
        let other = match own.filter(|own| !latin(own)) {
            Some(own) => Some(own),
            None => fallback.filter(|_| !english),
        };
        std::iter::once(picked).chain(other).collect()
    }

    fn own(&self, region: &Region) -> Option<usize> {
        let usual = self.national(region)?;
        let keys = Keys::of(&self.context, &self.layouts[usual])?;
        if keys.qwertz() {
            return self.qwerty(region, &keys).or(Some(usual));
        }
        keys.latin().then_some(usual)
    }

    /// The layout of the region's country and language, or of one of them.
    /// A layout itself goes before its variants.
    fn national(&self, region: &Region) -> Option<usize> {
        let fit = |layout: &Layout| {
            (
                layout.countries.contains(&region.country),
                layout.languages.contains(&region.language),
                layout.variant.is_empty(),
            )
        };
        (0..self.layouts.len())
            .rev()
            .filter(|&i| {
                let (country, language, _) = fit(&self.layouts[i]);
                country || language
            })
            .max_by_key(|&i| fit(&self.layouts[i]))
    }

    /// Of the language's layouts with Y and Z in their QWERTY places, the one
    /// with the fewest keys that differ from `usual`.
    fn qwerty(&self, region: &Region, usual: &Keys) -> Option<usize> {
        self.layouts
            .iter()
            .enumerate()
            .filter(|(_, layout)| layout.languages.contains(&region.language))
            .filter_map(|(i, layout)| Some((i, Keys::of(&self.context, layout)?)))
            .filter(|(_, keys)| keys.qwerty())
            .min_by_key(|(_, keys)| keys.differences(usual))
            .map(|(i, _)| i)
    }
}
