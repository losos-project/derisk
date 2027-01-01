//! Developers' websites, and LosOS's word on how they are reached.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use derisk_profiles::{Address, Answer, Fault, Web};
use derisk_store::{
    Page, StoreModel,
    flatpak::Stop,
    stores::{Ended, Programs},
};
use image::RgbImage;

use super::fake::Fake;

/// What one of LosOS's commands prints, or the code it ends with.
pub type Says = Result<&'static str, i32>;

#[derive(Clone, Default)]
pub struct Net {
    pages: HashMap<&'static str, &'static str>,
    says: HashMap<&'static str, Says>,
    through: Arc<Mutex<Vec<Option<String>>>>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Net {
    /// An app whose developer signed in to prove it.
    pub const fn app() -> &'static str {
        "org.example.Paint"
    }

    /// One that has the page of that developer.
    pub fn painter() -> Self {
        let user = "https://api.github.com/users/painter";
        Self::default().with(user, r#"{"bio": "I paint"}"#)
    }

    pub fn with(mut self, address: &'static str, page: &'static str) -> Self {
        self.pages.insert(address, page);
        self
    }

    pub fn saying(mut self, command: &'static str, says: Says) -> Self {
        self.says.insert(command, says);
        self
    }

    /// The store on it, loaded.
    pub fn loaded(&self) -> StoreModel {
        let flatpak = Arc::new(Fake::default());
        let mut store = StoreModel::with(flatpak, Fake::reviews, Arc::new(self.clone()));
        Fake::settle(&mut store);
        store
    }

    /// The same, with the developer's page opened.
    pub fn store(&self) -> StoreModel {
        let mut store = self.loaded();
        Self::open(&mut store);
        store
    }

    /// Opens the developer's page and waits for them.
    pub fn open(store: &mut StoreModel) {
        store.go(Page::Developer(Self::app().into()));
        let app = store.apps().get(Self::app()).unwrap().clone();
        store.ask_developer(&app);
        assert!(store.waiting());
        Fake::until(store, "the developer", |store| !store.waiting());
    }

    /// The proxies it was asked through.
    pub fn through(&self) -> Vec<Option<String>> {
        self.through.lock().unwrap().clone()
    }

    /// The addresses it was asked for.
    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

impl Web for Net {
    fn get(&self, address: &Address, _: u64) -> Result<Answer, Fault> {
        let asked = address.to_string();
        self.asked.lock().unwrap().push(asked.clone());
        let page = self.pages.get(asked.as_str());
        let page = page.map(|page| Answer::new(address.clone(), page.as_bytes().to_vec()));
        page.ok_or_else(|| Fault::Refused(address.host().into(), 404))
    }
}

impl Programs for Net {
    fn run(
        &self,
        _: &str,
        args: &[&str],
        _: &Stop,
        _: &mut dyn FnMut(&str),
    ) -> Result<String, Ended> {
        match self.says.get(args[0]) {
            Some(Ok(says)) => Ok((*says).to_owned()),
            Some(&Err(code)) => Err(Ended {
                code: Some(code),
                why: "no such command".into(),
            }),
            None => Err(Ended::from("not installed".to_owned())),
        }
    }

    fn start(&self, _: &str, _: &[&str]) -> Result<(), String> {
        Ok(())
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        Err(path.into())
    }

    fn data(&self) -> String {
        String::new()
    }

    fn web(&self, proxy: Option<&str>) -> Result<Box<dyn Web>, Fault> {
        let proxy = proxy.map(str::to_owned);
        self.through.lock().unwrap().push(proxy);
        Ok(Box::new(self.clone()))
    }

    fn decode(&self, bytes: &[u8]) -> Result<RgbImage, String> {
        assert_eq!(bytes, b"a picture");
        Ok(RgbImage::new(1280, 320))
    }
}
