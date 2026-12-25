//! Publishing the theme.

use derisk_actions::systemd;
use mcsapi_compositor::canvas::Theme;
use tracing::warn;

use super::session::Session;

impl Session {
    /// Takes the theme from the current settings for the chrome and core
    /// apps, and publishes it for everything else ([`derisk_shell_ui::theme`]).
    pub(super) fn apply_theme(&mut self) {
        let settings = self.settings.current();
        let library = mcsapi_theme::Library::xdg("derisk");
        let (theme, error) = settings.theme_spec(&library);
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
                derisk_settings_model::ColorScheme::Dark => "derisk-dark".to_owned(),
                derisk_settings_model::ColorScheme::Light => "derisk-light".to_owned(),
            },
            id => id.as_str().to_owned(),
        };
        let Some(dir) = derisk_shell_ui::theme::runtime_dir() else {
            return;
        };
        if let Err(error) = derisk_shell_ui::theme::publish(&dir, &id, &theme) {
            warn!("publishing the theme to {}: {error}", dir.display());
        }
        self.theme_env =
            derisk_shell_ui::theme::environment(&dir, &theme, std::env::var_os("XDG_CONFIG_DIRS"));
        // Only a real session (--execute) changes the user's GSettings and
        // activation environment, and only when the icon or cursor theme
        // moved, since this runs on every settings change.
        let synced = (theme.icons.theme.clone(), theme.icons.cursor.clone());
        if self.execute && self.synced_icons.as_ref() != Some(&synced) {
            for argv in derisk_shell_ui::theme::icon_theme_argv(&theme.icons.theme).chain(
                derisk_shell_ui::theme::cursor_theme_argv(&theme.icons.cursor),
            ) {
                let failed = match systemd::run(&argv) {
                    Ok(output) if output.status.success() => None,
                    Ok(output) => Some(String::from_utf8_lossy(&output.stderr).trim().to_owned()),
                    Err(error) => Some(error.to_string()),
                };
                if let Some(error) = failed {
                    warn!("{}: {error}", argv[0]);
                }
            }
            self.synced_icons = Some(synced);
        }
    }
}
