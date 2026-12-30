//! Which apps draw with the graphics card.

/// The apps that do not use the graphics card. Every other one does; the
/// desktop itself never does.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Graphics {
    /// By app ID. The ID of Android, Windows or macOS stands for the whole
    /// system and its apps. Flatpak apps are not here: Flatpak keeps theirs
    /// among its overrides.
    pub off: Vec<String>,
}

impl Graphics {
    /// Whether `app`, an app ID or a desktop file ID, may use the card.
    #[must_use]
    pub fn allows(&self, app: &str) -> bool {
        !self.off.iter().any(|off| off == Self::id(app))
    }

    /// Lets `app` use the card, or not.
    pub fn allow(&mut self, app: &str, on: bool) {
        let app = Self::id(app);
        self.off.retain(|off| off != app);
        if !on {
            self.off.push(app.to_owned());
        }
    }

    fn id(app: &str) -> &str {
        app.strip_suffix(".desktop").unwrap_or(app)
    }
}
