//! A category for an app that names none, from the words it uses.

use super::Category;
use crate::appstream::Component;

impl Category {
    /// Words that, in an app's keywords, name or summary, speak of this
    /// category, for an app that names no category at all.
    fn words(self) -> &'static [&'static str] {
        match self {
            Self::AudioVideo => &[
                "music", "audio", "video", "player", "podcast", "radio", "sound", "movie",
                "stream", "media",
            ],
            Self::Development => &[
                "developer",
                "development",
                "programming",
                "code",
                "git",
                "compiler",
                "debug",
                "sdk",
                "api",
                "ide",
                "build",
                "flatpak",
                "appstream",
            ],
            Self::Education => &[
                "learn",
                "learning",
                "education",
                "school",
                "teach",
                "language",
            ],
            Self::Games => &["game", "games", "play", "puzzle", "arcade", "chess"],
            Self::Graphics => &[
                "image", "images", "photo", "draw", "paint", "3d", "svg", "picture",
            ],
            Self::Internet => &[
                "browser",
                "chat",
                "email",
                "mail",
                "download",
                "torrent",
                "ssh",
                "vpn",
                "network",
                "web",
                "messenger",
            ],
            Self::Productivity => &[
                "document",
                "spreadsheet",
                "pdf",
                "notes",
                "calendar",
                "finance",
                "markdown",
                "office",
                "todo",
            ],
            Self::Science => &[
                "math",
                "physics",
                "chemistry",
                "astronomy",
                "science",
                "opencl",
            ],
            Self::System => &[
                "system", "disk", "monitor", "firmware", "driver", "terminal", "shell", "backup",
                "security", "vulkan", "gpu", "device",
            ],
            Self::Utilities => &[
                "file",
                "files",
                "tool",
                "utility",
                "converter",
                "calculator",
            ],
        }
    }
}

/// The category an app that names none speaks of most: its keywords count
/// twice, the words of its name and summary once.
pub(super) fn guess(app: &Component) -> Option<Category> {
    let words = |text: &str| {
        text.split(|c: char| !c.is_alphanumeric())
            .map(str::to_lowercase)
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
    };
    let keywords: Vec<String> = app.keywords.iter().flat_map(|k| words(k)).collect();
    let text: Vec<String> = words(&app.name)
        .into_iter()
        .chain(words(&app.summary))
        .chain(app.id.rsplit('.').next().map(str::to_lowercase))
        .collect();
    Category::ALL
        .into_iter()
        .map(|category| {
            let hits = |list: &[String]| {
                list.iter()
                    .filter(|w| category.words().contains(&w.as_str()))
                    .count()
            };
            (2 * hits(&keywords) + hits(&text), category)
        })
        .filter(|(score, _)| *score > 0)
        // The first category in `ALL` wins a tie.
        .min_by_key(|&(score, category)| {
            (
                std::cmp::Reverse(score),
                Category::ALL.iter().position(|&c| c == category),
            )
        })
        .map(|(_, category)| category)
}
