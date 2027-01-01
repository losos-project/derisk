//! The icons of apps and files, as the windows of the session's GPUI app take them.

use std::collections::HashMap;

use derisk_gpui_shell::icon::Icon;
use derisk_icons::{FileKind, FileTypes};
use derisk_shell::shell::Shell;

#[derive(Default)]
pub(super) struct Icons {
    /// Icon files by the icon theme's generation and the icon's name.
    files: HashMap<(u64, String), Option<String>>,
    /// Read when the first file is shown.
    types: Option<FileTypes>,
}

impl Icons {
    /// The size, in pixels, icons are looked up at: crisp on a HiDPI screen.
    const SIDE: u32 = 64;

    /// The icon of `app`: its own, else `glyph`, else its initial.
    pub(super) fn app(&mut self, shell: &Shell, app: &str, glyph: &str) -> Icon {
        let look = shell.apps.look(app);
        match self.file(look.icon) {
            Some(file) => Icon::File(file),
            None if !glyph.is_empty() => Icon::Glyph(glyph.to_owned()),
            None => {
                let initial = look.name.chars().take(1).flat_map(char::to_uppercase);
                Icon::Initial(initial.collect())
            }
        }
    }

    /// The icon theme's picture called `name`, or `glyph`.
    pub(super) fn named(&mut self, name: &str, glyph: &str) -> Icon {
        let file = self.file(name);
        file.map_or_else(|| Icon::Glyph(glyph.to_owned()), Icon::File)
    }

    /// The icon theme's picture for a file of `kind`.
    pub(super) fn document(&mut self, kind: FileKind<'_>) -> Icon {
        let types = self.types.get_or_insert_with(FileTypes::installed);
        let mut icons = types.icons(kind).into_iter();
        let file = icons.find_map(|icon| self.file(&icon));
        file.map_or_else(|| Icon::Action(kind.symbol().to_owned()), Icon::File)
    }

    /// The file of the icon called `name`.
    pub(super) fn file(&mut self, name: &str) -> Option<String> {
        // Changing the icon theme shows its icons.
        let key = (derisk_icons::generation(), name.to_owned());
        let file = self.files.entry(key).or_insert_with(|| {
            let file = derisk_icons::find(name, Self::SIDE)?;
            Some(file.to_string_lossy().into_owned())
        });
        file.clone()
    }
}
