//! The links on an app's page.

/// A link an app's page shows.
#[derive(Debug)]
pub struct Link;

impl Link {
    /// What an AppStream `<url type>` is called on an app's page, for the ones
    /// worth a link.
    #[must_use]
    pub fn name(kind: &str) -> Option<&'static str> {
        Some(match kind {
            "homepage" => "Website",
            "bugtracker" => "Report a problem",
            "help" => "Help",
            "faq" => "Questions",
            "donation" => "Donate",
            "translate" => "Translate",
            "contribute" => "Contribute",
            "vcs-browser" => "Source code",
            "contact" => "Contact",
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
