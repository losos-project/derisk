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

#[cfg(not(target_arch = "wasm32"))]
pub use local::Local;
pub use ref_file::RefFile;
pub use stop::{Running, Stop, Stops};

/// The remote the store offers apps from.
pub const REMOTE: &str = "flathub";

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
}

impl Installed {
    /// Whether it is part of LosOS Desktop: derisk's own apps, which the
    /// system installs from its remote and lets nobody remove.
    #[must_use]
    pub fn comes_with_the_system(&self) -> bool {
        self.origin == "losos" && self.installation == "system"
    }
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

    /// The bytes of `path`, a file of the system installation.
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

    /// The bytes at `address`, a screenshot on Flathub's own server.
    ///
    /// # Errors
    /// When it is not there, or cannot be reached.
    fn fetch(&self, address: &str) -> Result<Vec<u8>, String>;

    /// The installations a catalogue is looked for in, in order.
    fn installations(&self) -> Vec<String> {
        vec!["/var/lib/flatpak".into()]
    }
}

/// The architecture as flatpak names it, which for the two the OS runs on
/// is Rust's own name.
#[must_use]
pub fn arch() -> &'static str {
    std::env::consts::ARCH
}

/// Where `remote`'s catalogue is in an installation: flatpak 1.x writes the
/// compressed one, and the uncompressed one older trees still have.
#[must_use]
pub fn catalogue_paths(installation: &str, remote: &str) -> [String; 2] {
    let dir = format!("{installation}/appstream/{remote}/{}/active", arch());
    [
        format!("{dir}/appstream.xml.gz"),
        format!("{dir}/appstream.xml"),
    ]
}

/// Where a cached icon is: `icons/<size>x<size>/<file>` beside the
/// catalogue.
#[must_use]
pub fn icon_path(installation: &str, remote: &str, file: &str, size: u32) -> String {
    format!(
        "{installation}/appstream/{remote}/{}/active/icons/{size}x{size}/{file}",
        arch()
    )
}

/// `flatpak list --app --columns=application,version,branch,origin,installation`'s
/// output, tab-separated as flatpak prints it to a pipe.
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
        })
    })
}

/// The arguments that list the installed apps.
pub const LIST: [&str; 3] = [
    "list",
    "--app",
    "--columns=application,version,branch,origin,installation",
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
        || "flatpak failed".into(),
        |l| {
            let said = l.strip_prefix("error: ").or(l.strip_prefix("Error: "));
            said.map(str::to_owned).unwrap_or(l)
        },
    )
}
