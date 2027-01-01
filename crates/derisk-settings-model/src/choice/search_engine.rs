//! The web search engines the screen offers and the palette can use.

use derisk_words::t;
use std::fmt::Write as _;

/// A web search engine the palette can send a query to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SearchEngine {
    /// DuckDuckGo.
    DuckDuckGo,
    /// Google.
    Google,
    /// Microsoft Bing.
    Bing,
    /// Startpage.
    Startpage,
    /// Brave Search.
    Brave,
    /// Ecosia.
    Ecosia,
    /// Qwant.
    Qwant,
    /// Mojeek.
    Mojeek,
}

impl SearchEngine {
    /// Every engine. Not an order to show them in: see [`ChoiceUi`](super::ChoiceUi).
    pub const ALL: [Self; 8] = [
        Self::DuckDuckGo,
        Self::Google,
        Self::Bing,
        Self::Startpage,
        Self::Brave,
        Self::Ecosia,
        Self::Qwant,
        Self::Mojeek,
    ];

    /// The settings file's name for it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DuckDuckGo => "duckduckgo",
            Self::Google => "google",
            Self::Bing => "bing",
            Self::Startpage => "startpage",
            Self::Brave => "brave",
            Self::Ecosia => "ecosia",
            Self::Qwant => "qwant",
            Self::Mojeek => "mojeek",
        }
    }

    /// The engine named `text` in the settings file.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|e| e.as_str() == text)
    }

    /// Its name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::DuckDuckGo => "DuckDuckGo",
            Self::Google => "Google",
            Self::Bing => "Bing",
            Self::Startpage => "Startpage",
            Self::Brave => "Brave Search",
            Self::Ecosia => "Ecosia",
            Self::Qwant => "Qwant",
            Self::Mojeek => "Mojeek",
        }
    }

    /// One line about it, in the same plain register for every engine.
    #[must_use]
    pub fn summary(self) -> &'static str {
        match self {
            Self::DuckDuckGo => t!("Private search without a profile of you"),
            Self::Google => t!("Search from Google"),
            Self::Bing => t!("Search from Microsoft"),
            Self::Startpage => t!("Google results without tracking"),
            Self::Brave => t!("An independent index from Brave"),
            Self::Ecosia => t!("Uses its profits to plant trees"),
            Self::Qwant => t!("A European search engine"),
            Self::Mojeek => t!("An independent index from the UK"),
        }
    }

    /// The results page for `query`. The query is percent-encoded, so the
    /// URL is always one of these sites and nothing a query can redirect.
    #[must_use]
    pub fn url(self, query: &str) -> String {
        let base = match self {
            Self::DuckDuckGo => "https://duckduckgo.com/?q=",
            Self::Google => "https://www.google.com/search?q=",
            Self::Bing => "https://www.bing.com/search?q=",
            Self::Startpage => "https://www.startpage.com/do/search?q=",
            Self::Brave => "https://search.brave.com/search?q=",
            Self::Ecosia => "https://www.ecosia.org/search?q=",
            Self::Qwant => "https://www.qwant.com/?q=",
            Self::Mojeek => "https://www.mojeek.com/search?q=",
        };
        let mut url = String::from(base);
        for byte in query.trim().bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                    url.push(byte as char);
                }
                b' ' => url.push('+'),
                _ => {
                    let _ = write!(url, "%{byte:02X}");
                }
            }
        }
        url
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_urls_keep_the_query_inside_the_query_string() {
        assert_eq!(
            SearchEngine::Google.url(" a/b?c#d "),
            "https://www.google.com/search?q=a%2Fb%3Fc%23d"
        );
        assert_eq!(
            SearchEngine::Mojeek.url("žltý"),
            "https://www.mojeek.com/search?q=%C5%BElt%C3%BD"
        );
        for engine in SearchEngine::ALL {
            assert_eq!(SearchEngine::parse(engine.as_str()), Some(engine));
            assert!(engine.url("x").starts_with("https://"));
        }
    }
}
