//! The links on an app's page.

use derisk_words::t;

/// A link an app's page shows.
#[derive(Debug)]
pub struct Link;

impl Link {
    /// What an AppStream `<url type>` is called on an app's page, for the ones
    /// worth a link.
    #[must_use]
    pub fn name(kind: &str) -> Option<&'static str> {
        Some(match kind {
            "homepage" => t!("Website"),
            "bugtracker" => t!("Report a problem"),
            "help" => t!("Help"),
            "faq" => t!("Questions"),
            "donation" => t!("Donate"),
            "translate" => t!("Translate"),
            "contribute" => t!("Contribute"),
            "vcs-browser" => t!("Source code"),
            "contact" => t!("Contact"),
            _ => return None,
        })
    }

    /// Opens a link in the person's browser.
    pub fn open(url: &str) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Err(error) = std::process::Command::new("xdg-open")
            .arg(url)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            tracing::warn!(%error, url, "cannot open a link");
        }
        #[cfg(target_arch = "wasm32")]
        let _ = url;
    }
}
