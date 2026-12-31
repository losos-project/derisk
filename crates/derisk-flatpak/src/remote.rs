//! Where flatpak gets apps from.

/// A remote that flatpak has on this computer.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Remote {
    /// What flatpak calls it: `flathub`.
    pub name: String,
    /// What it calls itself: `Flathub`.
    pub title: String,
    /// The address of its repository.
    pub url: String,
    /// Whether this person alone has it, and not the whole computer.
    pub own: bool,
    /// Whether it lists its apps, which one that came with a single app's
    /// file does not.
    pub listed: bool,
}

impl Remote {
    /// The columns of `flatpak remotes` that [`Remote::parse`] reads.
    pub const COLUMNS: &str = "--columns=name,title,url,options";

    /// The remotes in what `flatpak remotes` prints to a pipe.
    pub fn parse(output: &str) -> impl Iterator<Item = Self> + '_ {
        output.lines().filter_map(|line| {
            let mut columns = line.split('\t').map(str::trim);
            let name = columns.next().filter(|name| !name.is_empty())?;
            // A column with nothing in it is a dash.
            let title = columns
                .next()
                .filter(|title| !matches!(*title, "" | "-"))
                .unwrap_or(name);
            let url = columns.next().unwrap_or_default();
            let options = columns.next().unwrap_or_default();
            let has = |option| options.split(',').any(|other| other == option);
            Some(Self {
                name: name.to_owned(),
                title: title.to_owned(),
                url: url.to_owned(),
                own: has("user"),
                listed: !has("no-enumerate"),
            })
        })
    }

    /// What tells flatpak which of its installations it is in.
    #[must_use]
    pub const fn flag(&self) -> &'static str {
        if self.own { "--user" } else { "--system" }
    }

    /// Whether `address` is on its own server.
    #[must_use]
    pub fn serves(&self, address: &str) -> bool {
        Self::host(&self.url).is_some_and(|host| Self::host(address) == Some(host))
    }

    /// The server in `address`.
    #[must_use]
    pub fn host(address: &str) -> Option<&str> {
        let (_, rest) = address.split_once("://")?;
        rest.split(['/', ':'])
            .next()
            .filter(|host| !host.is_empty())
    }
}
