//! Keeping an app off the graphics card.

use derisk_guests::Guest;
use mcsapi_compositor::Renderer;

use super::Session;

impl Session {
    /// `command`, which starts `app`, told to draw on the processor if
    /// Settings keeps that app off the graphics card.
    pub(super) fn drawing(&self, app: &str, command: Vec<String>) -> Vec<String> {
        let Some(program) = command.first() else {
            return command;
        };
        let app = match Guest::opened_by(program) {
            Some(guest) => guest.app_id(),
            None => app,
        };
        if self.settings.current().graphics.allows(app) {
            return command;
        }
        let variables = Renderer::Software
            .environment()
            .map(|(name, value)| format!("{name}={}", value.to_string_lossy()));
        std::iter::once("env".to_owned())
            .chain(variables)
            .chain(command)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use derisk_shell::effects::SettingsWatch;

    use super::super::{Options, Session};

    #[test]
    fn an_app_switched_off_is_told_to_draw_on_the_processor() {
        let file = std::env::temp_dir().join(format!("derisk-drawing-{}", std::process::id()));
        std::fs::write(&file, "graphics.off = steam,org.derisk.windows\n").unwrap();
        let mut session = Session::new(&Options {
            size: (1920, 1080),
            ..Options::default()
        });
        session.settings = SettingsWatch::new(Some(file.clone()));
        session.settings.poll();
        std::fs::remove_file(file).unwrap();

        let starts = |app: &str, program: &str| {
            let command = vec![program.to_owned(), "--now".to_owned()];
            let told = session.drawing(app, command.clone());
            assert!(told.ends_with(&command));
            (told.len() > 2).then(|| told[0].clone())
        };
        assert_eq!(starts("firefox.desktop", "firefox"), None);
        assert_eq!(starts("steam.desktop", "steam").as_deref(), Some("env"));
        // An app inside Windows goes by Windows' own switch.
        let notepad = starts("windows.notepad.desktop", "windows-app-support");
        assert_eq!(notepad.as_deref(), Some("env"));
        assert_eq!(starts("android.maps.desktop", "android-app-support"), None);
    }
}
