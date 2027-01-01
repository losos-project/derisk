//! The store from the outside, on a small catalogue of its own.

mod about;
mod answers;
mod cancel;
mod catalogue;
mod developers;
mod failures;
mod fake;
mod ids;
mod install;
mod los;
mod net;
mod packages;
mod pages;
mod reading;
mod remotes;
mod stores;
mod themed;
mod threads;
mod trials;
mod unlisted;
mod updates;
mod xml;

use derisk_store::{
    Catalog,
    appstream::{self, Language},
};

const FIXTURE: &str = include_str!("../data/appstream.xml");

fn components(locale: &str) -> Vec<appstream::Component> {
    appstream::parse(FIXTURE.as_bytes(), &Language::new(locale)).unwrap()
}

fn catalog() -> Catalog {
    Catalog::new(components("C"))
}
