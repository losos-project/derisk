//! A remote's AppStream catalogue, read as a stream.
//!
//! flatpak keeps each remote's catalogue at
//! `appstream/<remote>/<arch>/active/appstream.xml.gz` in its installation,
//! with the icons it names under `icons/<size>x<size>/` beside it. Flathub's
//! is some 50 MB of XML once inflated, every string in dozens of languages,
//! so it is read element by element and only what the store shows, in the
//! person's language or else untranslated, is kept.

mod about;
mod age;
mod date;
mod draft;
mod element;
mod language;
mod pictures;
mod proof;
mod xml;

use std::io::{BufRead, BufReader, Read};

pub use date::parse_date;
pub use language::{Language, session_locale};
pub use proof::VerifiedBy;
use xml::parse_xml;

use crate::Offer;

/// What a component is, as its `type` attribute says.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Kind {
    /// `desktop-application`, once `desktop`: an app with a window.
    Desktop,
    /// `console-application`: a program for a terminal.
    Console,
    /// Runtimes, extensions, fonts, codecs: nothing a person opens.
    #[default]
    Other,
}

/// A block of a description: AppStream's `<p>`, `<li>` of `<ul>` or `<ol>`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Block {
    /// A paragraph.
    Paragraph(String),
    /// A list item.
    Item(String),
}

impl Block {
    /// The block's text.
    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::Paragraph(text) | Self::Item(text) => text,
        }
    }
}

/// One `<release>`: a version, when it came out, and its notes.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Release {
    /// Its version string.
    pub version: String,
    /// When it came out, in seconds since 1970, from `timestamp` or `date`.
    pub timestamp: Option<i64>,
    /// Whether it is a development release (`type="development"`).
    pub development: bool,
    /// Its release notes, which many apps leave out.
    pub notes: Vec<Block>,
}

/// One component of the catalogue, with what the store shows of it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Component {
    /// Its AppStream ID, which for a Flatpak is mostly its application ID:
    /// [`crate::App::id`] says which that is.
    pub id: String,
    /// What it is.
    pub kind: Kind,
    /// Its name.
    pub name: String,
    /// Its one-line summary.
    pub summary: String,
    /// Its long description.
    pub description: Vec<Block>,
    /// Who makes it.
    pub developer: String,
    /// Its licence, an SPDX expression.
    pub license: String,
    /// Its freedesktop menu categories, main and additional, as listed.
    pub categories: Vec<String>,
    /// Its search keywords.
    pub keywords: Vec<String>,
    /// The file name of its cached icon, and the size it was cached at.
    pub icon: Option<(String, u32)>,
    /// Its releases, newest first, as AppStream lists them. Only the first
    /// [`RELEASES`] are kept.
    pub releases: Vec<Release>,
    /// Its links: `homepage`, `bugtracker`, `donation`, ... and the URL.
    pub urls: Vec<(String, String)>,
    /// Whether Flathub has verified that its developer publishes it.
    pub verified: bool,
    /// The website or account that proved it, which it may not say.
    pub verified_by: VerifiedBy,
    /// The addresses of its screenshots.
    pub screenshots: Vec<String>,
    /// From which age it suits people, 0 for all; `None` when it does not say.
    pub age: Option<u8>,
    /// Its Flatpak ref, `app/<id>/<arch>/<branch>`.
    pub bundle: Option<String>,
    /// The desktop file it is opened through.
    pub launchable: Option<String>,
    /// Where it comes from instead, for an app of another system.
    pub offer: Option<Box<Offer>>,
}

impl Component {
    /// Whether it is an app with a window that flatpak can install.
    #[must_use]
    pub fn is_app(&self) -> bool {
        let bundle = self.bundle.as_deref();
        self.kind == Kind::Desktop && bundle.is_some_and(|bundle| bundle.starts_with("app/"))
    }
}

/// How many releases of each component are kept: the front page shows the
/// newest, and an app's page the last few.
pub const RELEASES: usize = 6;

/// What [`parse`] could not read.
#[derive(Debug)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// Reads a catalogue, gzipped or not (the gzip magic decides), keeping the
/// text in `language` where it is translated into it.
///
/// # Errors
/// When it cannot be read or inflated, or is not whole XML.
pub fn parse(bytes: impl Read, language: &Language) -> Result<Vec<Component>, Error> {
    let mut input = BufReader::with_capacity(1 << 16, bytes);
    let gzipped = input
        .fill_buf()
        .map_err(|e| Error(e.to_string()))?
        .starts_with(&[0x1f, 0x8b]);
    if gzipped {
        let inflated = flate2::bufread::GzDecoder::new(input);
        parse_xml(BufReader::with_capacity(1 << 16, inflated), language)
    } else {
        parse_xml(input, language)
    }
}
