//! A consent dialog for the portal: "Take a screenshot?" with a button that
//! grants and one that declines, in an mcsapi `NativeDialog` window on the
//! desktop theme. `derisk-gpui ask` runs it and answers with its exit status,
//! so the portal, an async D-Bus service with no windows of its own, shows it
//! by spawning a process.

#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
mod dialog;

use derisk_words::t;
use mcsapi_ui::dialog::ParentWindow;

/// What the dialog asks, as the portal's `Access` dialog takes it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Question {
    /// The window's title, such as the asking app's name.
    pub app: String,
    /// The heading, a question.
    pub title: String,
    /// The line under it.
    pub subtitle: String,
    /// Smaller print.
    pub body: String,
    /// The label on the button that grants.
    pub grant: String,
    /// The label on the button that declines.
    pub deny: String,
    /// The asking app's window, as the portal request names it.
    pub parent: ParentWindow,
}

impl Question {
    /// Reads `--title`, `--subtitle`, `--body`, `--grant` ("Allow"), `--deny`
    /// ("Deny"), `--app` and `--parent`, each followed by its value.
    ///
    /// # Errors
    /// An option is unknown or has no value, or there is no title.
    pub fn from_args(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut question = Self {
            grant: t!("Allow").into(),
            deny: t!("Deny").into(),
            ..Self::default()
        };
        let mut args = args.into_iter();
        while let Some(flag) = args.next() {
            let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
            match flag.as_str() {
                "--title" => question.title = value,
                "--subtitle" => question.subtitle = value,
                "--body" => question.body = value,
                "--grant" => question.grant = value,
                "--deny" => question.deny = value,
                "--app" => question.app = value,
                "--parent" => {
                    question.parent = value.parse().map_err(|e| format!("--parent: {e}"))?;
                }
                _ => return Err(format!("unknown option {flag}")),
            }
        }
        if question.title.is_empty() {
            return Err("--title is required".into());
        }
        Ok(question)
    }

    /// The arguments [`Question::from_args`] reads back into this question.
    pub fn to_args(&self) -> impl Iterator<Item = String> + '_ {
        [
            ("--title", &self.title),
            ("--subtitle", &self.subtitle),
            ("--body", &self.body),
            ("--grant", &self.grant),
            ("--deny", &self.deny),
            ("--app", &self.app),
        ]
        .into_iter()
        .filter(|(_, value)| !value.is_empty())
        .flat_map(|(flag, value)| [flag.to_owned(), value.clone()])
        .chain(
            (!self.parent.is_none())
                .then(|| ["--parent".to_owned(), self.parent.to_string()])
                .into_iter()
                .flatten(),
        )
    }
}

#[cfg(all(feature = "gpui", not(target_family = "wasm")))]
pub use dialog::ask;
