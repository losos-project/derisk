//! Publishing the theme.

use derisk_actions::systemd;
use derisk_settings_model::{ColorScheme, Settings};
use derisk_shell_ui::theme::{self, AppThemes, ForApps};
use mcsapi_compositor::canvas::Theme;
use mcsapi_theme::Library;
use tracing::warn;

use super::session::Session;

impl Session {
    /// Takes the theme from the current settings for the chrome and core
    /// apps, and publishes it for everything else ([`theme`](mod@theme)).
    pub(super) fn apply_theme(&mut self) {
        let settings = self.settings.current();
        let library = Library::xdg("derisk");
        let (theme, error) = settings.theme_spec(&library);
        let theme = self.sized(theme);
        if let Some(error) = error {
            warn!(
                "theme {}: {error}; using the automatic theme",
                settings.appearance.theme
            );
        }
        self.ui.theme = Theme::from(&theme);
        self.ui.tokens = theme.tokens();
        // The chrome and the core apps share this process, so they all
        // draw from the icon theme the theme names.
        derisk_shell_ui::icons::set_theme(&theme.icons.theme);
        let id = match settings.appearance.theme {
            id if id.is_automatic() => match settings.appearance.scheme {
                ColorScheme::Dark => "derisk-dark".to_owned(),
                ColorScheme::Light => "derisk-light".to_owned(),
            },
            id => id.as_str().to_owned(),
        };
        let Some(dir) = theme::runtime_dir() else {
            return;
        };
        // Only a real session (--execute) changes the person's home, their
        // GSettings and the activation environment.
        let apps = self
            .execute
            .then(AppThemes::of_session)
            .flatten()
            .and_then(|apps| {
                let other = Self::other_scheme(settings, &library);
                let other = other.map(|other| self.sized(other));
                apps.publish(&theme, other.as_ref())
                    .inspect_err(|error| warn!("the theme of other apps: {error}"))
                    .ok()
            });
        if let Err(error) = theme::publish(&dir, &id, &theme, apps.as_deref()) {
            warn!("publishing the theme to {}: {error}", dir.display());
        }
        if let Err(error) = ForApps::publish(&id, &theme) {
            warn!("publishing the theme for apps in a sandbox: {error}");
        }
        self.theme_env = theme::environment(&dir, &theme, std::env::var_os("XDG_CONFIG_DIRS"));
        let qt_style = AppThemes::qt_style(std::env::var_os(theme::QT_STYLE).as_deref());
        if apps.is_some() {
            let variable = |style: &str| (theme::QT_STYLE.to_owned(), style.to_owned());
            self.theme_env.extend(qt_style.map(variable));
        }
        if self.execute {
            let apps = apps
                .iter()
                .flat_map(|name| theme::app_theme_argv(&theme, name, qt_style));
            let commands = theme::icon_theme_argv(&theme.icons.theme)
                .chain(theme::cursor_theme_argv(&theme.icons.cursor))
                .chain(apps)
                .collect();
            self.sync_theme(commands);
        }
    }

    /// `theme`, compact unless there is a touchscreen.
    fn sized(&self, theme: mcsapi_theme::Theme) -> mcsapi_theme::Theme {
        if self.settings.touchscreen() {
            theme
        } else {
            theme.compact()
        }
    }

    /// The theme `settings` would select with the other of light and dark.
    /// `None` for a theme file, which is one or the other.
    fn other_scheme(settings: &Settings, library: &Library) -> Option<mcsapi_theme::Theme> {
        if !settings.appearance.theme.is_automatic() {
            return None;
        }
        let mut other = settings.clone();
        other.appearance.scheme = match settings.appearance.scheme {
            ColorScheme::Dark => ColorScheme::Light,
            ColorScheme::Light => ColorScheme::Dark,
        };
        Some(other.theme_spec(library).0)
    }

    /// Runs those of `commands` that did not run the last time, since this
    /// is called for every change of a setting.
    fn sync_theme(&mut self, commands: Vec<Vec<String>>) {
        for argv in &commands {
            if self.synced_theme.contains(argv) {
                continue;
            }
            let failed = match systemd::run(argv) {
                Ok(output) if output.status.success() => None,
                Ok(output) => Some(String::from_utf8_lossy(&output.stderr).trim().to_owned()),
                Err(error) => Some(error.to_string()),
            };
            if let Some(error) = failed {
                warn!("{}: {error}", argv[0]);
            }
        }
        self.synced_theme = commands;
    }
}
