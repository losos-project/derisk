//! Asking the websites of an app's developer, the way the person chose for
//! the stores of other systems.

use derisk_profiles::{Address, Finder, Lead, Profile, Web};
use derisk_words::t;
use image::{DynamicImage, RgbaImage};

use super::{icons::Picture, stores::Asker};
use crate::{Developer, stores::Tor};

impl Asker {
    /// The longest edge that a developer's picture is kept at, in pixels.
    const fn edge() -> u32 {
        640
    }

    /// Who made the app that `lead` is from.
    pub(super) fn developer(&self, lead: &Lead) -> Result<Option<Profile>, String> {
        let web = self.web()?;
        let found = Finder::new(web.as_ref()).find(lead);
        found.map_err(|fault| Developer::why(&fault))
    }

    /// A stranger's picture, so it is decoded where it can do no harm.
    pub(super) fn picture(&self, address: &str) -> Result<RgbaImage, String> {
        let unread = || t!("It is no address of a picture").to_owned();
        let address = Address::new(address).ok_or_else(unread)?;
        let answer = self.web()?.get(&address, 16 << 20);
        let answer = answer.map_err(|fault| Developer::why(&fault))?;
        let picture = self.programs.decode(answer.bytes())?;
        let picture = DynamicImage::from(picture).into_rgba8();
        Ok(Picture::at_most(Self::edge(), picture))
    }

    /// The way to the internet. Where the person chose Tor, it is Tor or
    /// nothing.
    fn web(&self) -> Result<Box<dyn Web>, String> {
        let proxy = match self.route()? {
            Some(Tor::On) => Some(self.run(&["proxy"]).map_err(|ended| ended.why)?),
            // Schizo mode sends everything through Tor already.
            Some(Tor::Off | Tor::Always) | None => None,
        };
        let proxy = proxy.as_deref().map(str::trim);
        let web = self.programs.web(proxy);
        web.map_err(|fault| Developer::why(&fault))
    }

    /// How the stores are reached, or `None` on a computer without
    /// `losos-catalogues`. One that gives no answer is no such computer.
    fn route(&self) -> Result<Option<Tor>, String> {
        match self.run(&["route"]) {
            Ok(route) => match Tor::parse(&route) {
                Some(tor) => Ok(Some(tor)),
                None => Err(t!("It is not known whether Tor is to be used").to_owned()),
            },
            Err(ended) if ended.code.is_some() => Err(ended.why),
            Err(_) => Ok(None),
        }
    }
}
