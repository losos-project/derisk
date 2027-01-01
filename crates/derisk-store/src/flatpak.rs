//! What the store asks of flatpak, and what it answers.
//!
//! [`Local`] is this computer's. LosOS Desktop's `flatpak` opens each app in
//! a machine of its own, which changes nothing here.

#[cfg(not(target_arch = "wasm32"))]
mod local;
#[cfg(not(target_arch = "wasm32"))]
mod opened;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod program;
mod ref_file;
mod stop;

use derisk_words::t;
#[cfg(not(target_arch = "wasm32"))]
pub use local::Local;
pub use ref_file::RefFile;
pub use stop::{Running, Stop, Stops};

/// An installed app, as `flatpak list` lists it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Installed {
    /// Its application ID.
    pub id: String,
    /// Its version, which some apps leave empty.
    pub version: String,
    /// Its branch, `stable` for most.
    pub branch: String,
    /// The remote it came from.
    pub origin: String,
    /// `system` or `user`.
    pub installation: String,
    /// What the desktop calls it, or flatpak where it has no menu entry.
    pub name: String,
    /// What it does, in a line.
    pub summary: String,
    /// The file of its icon.
    pub icon: Option<String>,
}

impl Installed {
    /// Whether it is part of the desktop: one of this store's sisters or the
    /// LosOS app, by its ID, installed for everyone. The system lets nobody
    /// remove those.
    #[must_use]
    pub fn comes_with_the_system(&self) -> bool {
        let family = |id: &str| id.rsplit_once('.').map(|(family, _)| family.to_owned());
        self.installation != "user"
            && (self.id == crate::LOSOS_APP_ID || family(&self.id) == family(crate::APP_ID))
    }
}

/// What an installed app puts in the desktop's menu.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Exported {
    /// Its name.
    pub name: String,
    /// What it does, in a line.
    pub summary: String,
    /// The file of its icon.
    pub icon: Option<String>,
}

/// What is told why an app did not open after all.
pub type Failed = Box<dyn FnOnce(String) + Send>;

/// flatpak, or a test's stand-in for it.
pub trait Flatpak: Send + Sync {
    /// Runs `flatpak` with `args` until it ends or `stop` is asked, handing
    /// each line it prints to `line` as it comes, and returns them all.
    ///
    /// # Errors
    /// When flatpak fails, in its own words, or is ended.
    fn run(&self, args: &[&str], stop: &Stop, line: &mut dyn FnMut(&str))
    -> Result<String, String>;

    /// The bytes of `path`, a file in one of its installations.
    ///
    /// # Errors
    /// When the file cannot be read.
    fn read(&self, path: &str) -> Result<Vec<u8>, String>;

    /// Opens installed app `id` on the desktop, without waiting for it to
    /// end. `failed` is told why, should it end soon with an error.
    ///
    /// # Errors
    /// When it cannot be started.
    fn open(&self, id: &str, failed: Failed) -> Result<(), String>;

    /// Puts `contents`, a `.flatpakref` or `.flatpakrepo` opened on the host,
    /// where flatpak can read it as `name`, and returns its path there.
    ///
    /// # Errors
    /// When the file cannot be written.
    fn put(&self, name: &str, contents: &[u8]) -> Result<String, String>;

    /// The bytes at `address`, a screenshot on a remote's own server.
    ///
    /// # Errors
    /// When it is not there, or cannot be reached.
    fn fetch(&self, address: &str) -> Result<Vec<u8>, String>;

    /// What app `id` puts in the desktop's menu, by the files in `exports`.
    fn exported(&self, _exports: &str, _id: &str) -> Option<Exported> {
        None
    }
}

/// What `flatpak` prints when run with [`LIST`], tab-separated as it is to
/// a pipe.
pub fn parse_installed(output: &str) -> impl Iterator<Item = Installed> + '_ {
    output.lines().filter_map(|line| {
        let mut columns = line.split('\t').map(str::trim);
        let id = columns.next().filter(|id| !id.is_empty())?;
        Some(Installed {
            id: id.to_owned(),
            version: columns.next().unwrap_or_default().to_owned(),
            branch: columns.next().unwrap_or_default().to_owned(),
            origin: columns.next().unwrap_or_default().to_owned(),
            installation: columns.next().unwrap_or("system").to_owned(),
            name: columns.next().unwrap_or_default().to_owned(),
            summary: columns.next().unwrap_or_default().to_owned(),
            icon: None,
        })
    })
}

/// The arguments that list the installed apps.
pub const LIST: [&str; 3] = [
    "list",
    "--app",
    "--columns=application,version,branch,origin,installation,name,description",
];

/// The arguments that list the apps with an update waiting.
pub const UPDATES: [&str; 4] = ["remote-ls", "--updates", "--app", "--columns=application"];

/// The newest percentage in a line of flatpak's progress (`Installing…
/// ████▍ 45%  1.2 MB/s`), as a fraction.
#[must_use]
pub fn progress(line: &str) -> Option<f32> {
    line.split_whitespace().rev().find_map(|word| {
        let number: f32 = word.strip_suffix('%')?.parse().ok()?;
        (0.0..=100.0).contains(&number).then_some(number / 100.0)
    })
}

/// A line of flatpak's progress in words: without the bar it draws, as the
/// store draws one of its own.
#[must_use]
pub fn words(line: &str) -> String {
    let bar = |word: &str| word.chars().all(|c| ('█'..='▏').contains(&c));
    if progress(line).is_none() {
        return line.to_owned();
    }
    let words: Vec<&str> = line.split_whitespace().filter(|word| !bar(word)).collect();
    words.join(" ")
}

/// What to tell the person of a failed flatpak: its last error line, which
/// says what went wrong (`error: No remote refs found similar to ‘x’`). An
/// update tells each app's failure in a line before that one, and then
/// only that there were some.
#[must_use]
pub fn failure(stderr: &str, stdout: &str) -> String {
    let last = |text: &str| {
        text.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with("Hint: "))
            .rfind(|l| *l != "error: There were one or more errors")
            .map(str::to_owned)
    };
    last(stderr).or_else(|| last(stdout)).map_or_else(
        || t!("It failed without saying why").into(),
        |l| {
            let said = l.strip_prefix("error: ").or(l.strip_prefix("Error: "));
            said.map(str::to_owned).unwrap_or(l)
        },
    )
}
