//! What a program's desktop actions open.

use std::path::Path;

use crate::Program;

impl Program {
    /// The arguments that open the program through `action`, one of its
    /// `.desktop` file's, after its ID; `None` for an action it has not.
    /// Files starts in a folder under `home`, and programs with pages take
    /// the action's own name.
    #[must_use]
    pub fn action_args(self, action: &str, home: &Path) -> Option<Vec<String>> {
        let folder = |path: &Path| vec![path.to_string_lossy().into_owned()];
        let page = || vec![action.to_owned()];
        match (self, action) {
            (Self::Files, "new-window") => Some(folder(home)),
            (Self::Files, "documents") => Some(folder(&home.join("Documents"))),
            (Self::Files, "downloads") => Some(folder(&home.join("Downloads"))),
            (Self::Settings, page_name) => {
                derisk_settings::Page::from_action(page_name).map(|_| page())
            }
            (Self::Store, "installed")
            | (
                Self::Android
                | Self::Windows
                | Self::MacOs
                | Self::Ios
                | Self::IpadOs
                | Self::WatchOs
                | Self::TvOs
                | Self::HomeView
                | Self::MacOsArm64
                | Self::Ubuntu
                | Self::Fedora,
                "apps",
            ) => Some(page()),
            // Without a file the viewer opens on the newest screenshot.
            (Self::Editor, "new-document")
            | (Self::Viewer, "screenshots")
            | (Self::Monitor | Self::Calculator | Self::Machines, "new-window") => Some(Vec::new()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::Program;

    #[test]
    fn actions_open_folders_pages_and_windows() {
        let args = |program: Program, action| program.action_args(action, Path::new("/home/a"));
        let one = |arg: &str| Some(vec![arg.to_owned()]);
        assert_eq!(args(Program::Files, "documents"), one("/home/a/Documents"));
        assert_eq!(args(Program::Files, "new-window"), one("/home/a"));
        assert_eq!(args(Program::Settings, "network"), one("network"));
        assert_eq!(args(Program::Store, "installed"), one("installed"));
        assert_eq!(args(Program::Windows, "apps"), one("apps"));
        assert_eq!(args(Program::Ios, "apps"), one("apps"));
        assert_eq!(args(Program::Editor, "new-document"), Some(Vec::new()));
        for program in Program::all() {
            assert_eq!(args(program, "nope"), None, "{program:?}");
        }
    }
}
