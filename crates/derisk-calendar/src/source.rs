//! Where a calendar comes from: a file, or a link to one.

use std::{
    io::Read as _,
    path::{Path, PathBuf},
};

use derisk_sys::{env, fs};
use derisk_words::t;
use percent_encoding::percent_decode_str;
use serde::{Deserialize, Serialize};

/// Where a calendar comes from.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// A file on this computer.
    File(PathBuf),
    /// An `http` or `https` address, which may hold a secret of its own.
    Link(String),
}

/// Why a calendar could not be added or read.
#[derive(Debug, thiserror::Error)]
pub enum Problem {
    /// What was typed is neither a link nor a whole path.
    #[error("{}", t!("Type a link, or a path that starts with /."))]
    Unknown,
    /// It is there already.
    #[error("{}", t!("This calendar is already added."))]
    Twice,
    /// It has no calendar in it.
    #[error("{}", t!("There is no iCal calendar there."))]
    NotCalendar,
    /// It is more than a calendar would be.
    #[error("{}", t!("The calendar is larger than 16 MB."))]
    TooLarge,
    /// The server said no.
    #[error("{}", t!("The server answered with error %{code}.", code = .0))]
    Refused(u16),
    /// The server could not be asked.
    #[error("{}", t!("The link cannot be reached: %{why}", why = .0))]
    Unreachable(String),
    /// A file could not be read or written.
    #[error("{0}")]
    File(#[from] std::io::Error),
}

impl Source {
    /// The most that is read of one.
    const LARGEST: u64 = 16 * 1024 * 1024;

    /// What a person typed, pasted or opened: a link, `webcal` ones too, or
    /// the path of a file.
    ///
    /// # Errors
    ///
    /// When it is neither.
    pub fn parse(text: &str) -> Result<Self, Problem> {
        let text = text.trim();
        if let Some((scheme, rest)) = text.split_once("://") {
            let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
            let scheme = match scheme.to_ascii_lowercase().as_str() {
                "file" => {
                    let path = percent_decode_str(rest).decode_utf8();
                    let path = path.map_err(|_| Problem::Unknown)?;
                    return Self::local(&path);
                }
                // The same as https, for a program that takes calendars.
                "https" | "webcal" | "webcals" => "https",
                "http" => "http",
                _ => return Err(Problem::Unknown),
            };
            if host.is_empty() || rest.contains(char::is_whitespace) {
                return Err(Problem::Unknown);
            }
            return Ok(Self::Link(format!("{scheme}://{rest}")));
        }
        Self::local(text)
    }

    /// The file at `path`, where `~` is the person's folder.
    fn local(path: &str) -> Result<Self, Problem> {
        let path = match (path.strip_prefix("~/"), env::var_os("HOME")) {
            (Some(rest), Some(home)) => Path::new(&home).join(rest),
            _ => PathBuf::from(path),
        };
        path.is_absolute()
            .then_some(Self::File(path))
            .ok_or(Problem::Unknown)
    }

    /// What to call it when it has no name of its own: the file's name, or
    /// the server's.
    #[must_use]
    pub fn name(&self) -> String {
        match self {
            Self::File(path) => {
                let name = path.file_stem().unwrap_or(path.as_os_str());
                name.to_string_lossy().into_owned()
            }
            Self::Link(link) => {
                let rest = link
                    .split_once("://")
                    .map_or(link.as_str(), |(_, rest)| rest);
                let server = rest.split(['/', '?', '#']).next().unwrap_or(rest);
                // Without the password some links have in front.
                let server = server.rsplit('@').next().unwrap_or(server);
                server.to_owned()
            }
        }
    }

    /// Reads what is there now.
    pub(crate) fn fetch(&self) -> Result<Vec<u8>, Problem> {
        match self {
            Self::File(path) => Self::read(fs::File::open(path)?),
            Self::Link(link) => Self::get(link),
        }
    }

    fn read(from: impl std::io::Read) -> Result<Vec<u8>, Problem> {
        let mut bytes = Vec::new();
        from.take(Self::LARGEST + 1).read_to_end(&mut bytes)?;
        let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        if size > Self::LARGEST {
            return Err(Problem::TooLarge);
        }
        Ok(bytes)
    }

    #[cfg(not(target_family = "wasm"))]
    fn get(link: &str) -> Result<Vec<u8>, Problem> {
        use std::time::Duration;
        use ureq::tls::{RootCerts, TlsConfig};

        let tls = TlsConfig::builder().root_certs(RootCerts::PlatformVerifier);
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .tls_config(tls.build())
            // A server cannot send a secret link on without encryption.
            .https_only(link.starts_with("https://"))
            .timeout_global(Some(Duration::from_secs(30)))
            .build()
            .into();
        match agent.get(link).call() {
            Ok(answer) => Self::read(answer.into_body().into_reader()),
            Err(ureq::Error::StatusCode(code)) => Err(Problem::Refused(code)),
            Err(error) => Err(Problem::Unreachable(error.to_string())),
        }
    }

    #[cfg(target_family = "wasm")]
    fn get(_: &str) -> Result<Vec<u8>, Problem> {
        Err(Problem::Unreachable(
            t!("there is no network here").to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{Problem, Source};

    #[test]
    fn links_and_paths_are_told_apart() {
        let link = |link: &str| Source::Link(link.to_owned());
        let parsed = |text| Source::parse(text).unwrap();
        let google = "https://calendar.google.com/calendar/ical/a%40b/basic.ics";
        assert_eq!(parsed(google), link(google));
        assert_eq!(
            parsed(" webcal://a.org/x.ics "),
            link("https://a.org/x.ics")
        );
        assert_eq!(parsed("http://box.local/c"), link("http://box.local/c"));
        assert_eq!(
            parsed("file:///tmp/a%20%C4%8D.ics"),
            Source::File("/tmp/a č.ics".into())
        );
        for wrong in ["", "a.ics", "https://", "ftp://a.org/a.ics", "https://a b"] {
            let problem = Source::parse(wrong);
            assert!(matches!(problem, Err(Problem::Unknown)), "{wrong}");
        }
    }

    #[test]
    fn a_link_is_called_after_its_server_and_never_shows_its_secret() {
        let name = |text| Source::parse(text).unwrap().name();
        assert_eq!(
            name("https://me:secret@cal.example.org/private-1/a.ics"),
            "cal.example.org"
        );
        assert_eq!(name("/home/a/Work trips.ics"), "Work trips");
    }
}
