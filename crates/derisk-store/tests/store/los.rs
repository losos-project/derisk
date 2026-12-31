//! Stand-ins for LosOS's programs and the lists they keep.

use std::{collections::HashMap, sync::Arc, sync::Mutex};

use derisk_store::{
    StoreModel,
    flatpak::Stop,
    stores::{Ended, Programs},
};

use super::fake::Fake;

/// LosOS's programs as a test wants them.
#[derive(Default)]
pub struct Los {
    ran: Mutex<Vec<String>>,
    /// Which run fails, and how.
    fails: HashMap<&'static str, (i32, &'static str)>,
}

const FDROID: &str = r#"<components>
<component type="desktop-application"><id>fdroid/org.example.vault</id><name>Vault</name>
<summary>Keeps passwords</summary><releases><release version="2.1"/></releases>
<bundle type="losos-catalogues">fdroid/org.example.vault</bundle>
<custom><value key="losos::package">org.example.vault</value><value key="losos::icon">yes</value></custom>
</component>
<component type="desktop-application"><id>fdroid/org.example.duel</id><name>Duel</name>
<categories><category>Game</category></categories>
<bundle type="losos-catalogues">fdroid/org.example.duel</bundle>
<custom><value key="losos::package">org.example.duel</value></custom></component>
<component type="desktop-application"><id>new-store/1</id><name>From a store of tomorrow</name>
<bundle type="losos-catalogues">new-store/1</bundle></component>
</components>"#;

const RESULTS: &str = r#"{"platform": "android", "apps": {
"fdroid/org.example.vault": {"version": "2.1", "works": false, "why": "shows an empty window"},
"fdroid/org.example.duel": {"version": "9", "works": true}}}"#;

const PLAY: &str = r#"<components>
<component type="desktop-application"><id>play/com.example.bank</id><name>Your money</name>
<bundle type="losos-catalogues">play/com.example.bank</bundle>
<custom><value key="losos::package">com.example.bank</value><value key="losos::price">2 EUR</value></custom>
</component>
<component type="desktop-application"><id>play/org.example.vault</id><name>Vault for you</name>
<bundle type="losos-catalogues">play/org.example.vault</bundle>
<custom><value key="losos::package">org.example.vault</value></custom></component>
</components>"#;

const IPHONE: &str = r#"<components>
<component type="desktop-application"><id>iphone-app-store/42</id><name>Vault</name>
<bundle type="losos-catalogues">iphone-app-store/42</bundle>
<custom><value key="losos::problem">Encrypted.</value></custom></component>
</components>"#;

const OFFICE: &str = r#"{"name":"office.iso","what":"a disc with a Windows installer",
"system":"Windows","reach":"It sees your home folder.","setup":null,"installs":false}"#;

const DEB: &str = r#"{"name":"tool.deb","what":"a package for Debian or Ubuntu","system":"Ubuntu",
"reach":"It stays in Ubuntu.","setup":"Ubuntu is not set up yet.","installs":true}"#;

impl Programs for Los {
    fn run(
        &self,
        program: &str,
        args: &[&str],
        _: &Stop,
        line: &mut dyn FnMut(&str),
    ) -> Result<String, Ended> {
        let all = format!("{program} {}", args.join(" "));
        self.ran.lock().unwrap().push(all.clone());
        if let Some(&(code, why)) = self.fails.get(all.as_str()) {
            let why = why.to_owned();
            return Err(Ended {
                code: Some(code),
                why,
            });
        }
        line("Downloading 50%");
        Ok(match args {
            ["route"] => "direct\n",
            ["search", "play", _] => PLAY,
            ["search", "iphone-app-store", _] => IPHONE,
            ["about", file] if program == "losos-packages" => match *file {
                "/home/ann/tool.deb" => DEB,
                _ => OFFICE,
            },
            _ => "<components/>",
        }
        .to_owned())
    }

    fn start(&self, program: &str, args: &[&str]) -> Result<(), String> {
        let all = format!("{program} {}", args.join(" "));
        self.ran.lock().unwrap().push(all);
        Ok(())
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        match path {
            "/var/lib/losos-catalogues/fdroid/appstream.xml.gz" => Ok(FDROID.into()),
            path if path.ends_with("AppResults/x86_64/android/active/files/apps.json") => {
                Ok(RESULTS.into())
            }
            "/data/android-app-support/apps.tsv" => Ok("org.example.duel\tDuel\tuser\n".into()),
            _ => Err("not here".into()),
        }
    }

    fn data(&self) -> String {
        "/data".into()
    }
}

impl Los {
    /// With these runs ending so: a code, and what it said.
    pub fn failing<const N: usize>(fails: [(&'static str, (i32, &'static str)); N]) -> Self {
        Self {
            fails: HashMap::from(fails),
            ..Self::default()
        }
    }

    pub fn store(self) -> (Arc<Self>, StoreModel) {
        let los = Arc::new(self);
        let flatpak = Arc::new(Fake::default());
        let mut store = StoreModel::with(flatpak, Fake::reviews, los.clone());
        Fake::settle(&mut store);
        Fake::until(&mut store, "the lists", |s| s.stores.shelves.is_some());
        (los, store)
    }

    pub fn has_run(&self, what: &str) -> bool {
        self.ran.lock().unwrap().iter().any(|ran| ran == what)
    }

    pub fn times(&self, what: &str) -> usize {
        let ran = self.ran.lock().unwrap();
        ran.iter().filter(|ran| ran.starts_with(what)).count()
    }
}
