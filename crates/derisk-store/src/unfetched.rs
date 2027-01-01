//! Why flatpak could not fetch something, as the store tells it.

use derisk_words::t;
use std::sync::Arc;

use crate::Remote;

/// A failed `flatpak update --appstream`, or anything else that fetches.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Unfetched {
    /// The server did not answer: a remote's, or the one a file names.
    Unreachable(String),
    /// Anything else, in flatpak's words.
    Failed(String),
}

impl Unfetched {
    /// What `error` means on a computer that has `remotes`.
    #[must_use]
    pub fn new(error: String, remotes: &[Arc<Remote>]) -> Self {
        if Self::hides_why(&error) || Self::is_network(&error) {
            Self::Unreachable(Self::server(&error, remotes))
        } else {
            Self::Failed(error)
        }
    }

    /// Whether `error` is what `update --appstream` says of any failure to
    /// read the remote's summary. It goes on without one, then finds
    /// neither catalogue in the summary it lacks: `No such ref
    /// 'appstream2/x86_64' in remote flathub`, after this prefix. Mostly
    /// there is no network, but `remote-ls` tells the true reason.
    #[must_use]
    pub fn hides_why(error: &str) -> bool {
        error.starts_with("Error updating appstream2: ")
    }

    /// Whether `error` is of the way to a server: flatpak and OSTree say
    /// `While fetching <url>: [<number>] <text>`, with curl's number and
    /// text, neither of which is translated.
    fn is_network(error: &str) -> bool {
        if let Some((_, fetching)) = error.split_once("While fetching ") {
            let number = fetching
                .split_once(": [")
                .and_then(|(_, n)| n.split_once(']'));
            // Finding, connecting to or hearing from the server or a proxy.
            // Not a full disk (23) or a certificate (60), say.
            return number.is_none_or(|(number, _)| {
                matches!(
                    number.parse(),
                    Ok(5..=7 | 16 | 18 | 28 | 35 | 52 | 55 | 56 | 92 | 95..=97)
                )
            });
        }
        ["Could not resolve host", "Could not connect to server"]
            .iter()
            .any(|text| error.contains(text))
    }

    /// The server `error` is about: the title of the remote at the address
    /// in it or that it names, else the host in the address.
    fn server(error: &str, remotes: &[Arc<Remote>]) -> String {
        let host = Remote::host(error);
        let named = error.split_once("remote ").map(|(_, rest)| rest);
        let named = named.and_then(|rest| rest.split([';', ':', ' ']).next());
        let remote = remotes.iter().find(|remote| match host {
            Some(host) => Remote::host(&remote.url) == Some(host),
            None => named == Some(&remote.name),
        });
        let title = remote.map(|remote| remote.title.as_str());
        title.or(host).unwrap_or(t!("The server")).to_owned()
    }

    /// What to tell the person.
    #[must_use]
    pub fn told(self) -> String {
        match self {
            Self::Failed(error) => error,
            Self::Unreachable(server) => t!(
                "%{server} could not be reached. \
                 Check that this computer is online, then try again.",
                server
            ),
        }
    }
}
