//! An item's picture.

use std::path::Path;

use derisk_actions::tray::Pixels;

use crate::{props::Props, sandbox::Sandbox};

/// Which of an item's icons is meant.
#[derive(Clone, Copy)]
enum Kind {
    Usual,
    /// The one it shows while it wants a look.
    Attention,
}

impl Kind {
    /// The properties that have its name and its picture.
    fn properties(self) -> (&'static str, &'static str) {
        match self {
            Self::Usual => ("IconName", "IconPixmap"),
            Self::Attention => ("AttentionIconName", "AttentionIconPixmap"),
        }
    }
}

/// Finds an item's icon.
pub(super) struct Icon<'a> {
    pub(super) props: &'a Props,
    pub(super) files: &'a Sandbox,
}

impl Icon<'_> {
    /// How large it is wanted: sharp in the bar of a scaled screen too.
    const SIDE: u32 = 48;
    /// The folders of an icon theme an app comes with, nearest size first.
    const FOLDERS: [&'static str; 11] = [
        "symbolic", "scalable", "48x48", "64x64", "32x32", "128x128", "24x24", "22x22", "256x256",
        "512x512", "16x16",
    ];

    /// The icon to show now: as the item names or sends it, else its app's
    /// own. `None` when there is neither.
    pub(super) fn find(&self) -> Option<Pixels> {
        let wanted = self.props.text("Status") == Some("NeedsAttention");
        let attention = wanted.then_some(Kind::Attention);
        let mut kinds = attention.into_iter().chain([Kind::Usual]);
        kinds.find_map(|kind| self.of(kind)).or_else(|| {
            let apps = [self.files.app(), self.props.text("Id")];
            apps.into_iter().flatten().find_map(Self::themed)
        })
    }

    fn of(&self, kind: Kind) -> Option<Pixels> {
        let (name, picture) = kind.properties();
        let named = self.props.text(name).and_then(|name| self.named(name));
        named.or_else(|| self.props.picture(picture, Self::SIDE))
    }

    /// The icon `name`: a file, or a name in the folder the item gives, in
    /// the app's own themes, or in the desktop's.
    fn named(&self, name: &str) -> Option<Pixels> {
        if name.starts_with('/') {
            return self.file(name);
        }
        if name.contains('/') || name.starts_with('.') {
            return None;
        }
        let given = self.props.text("IconThemePath");
        let own = self.files.app().map(|_| "/app/share/icons");
        let mut folders = given.into_iter().chain(own);
        folders
            .find_map(|folder| self.within(folder, name))
            .or_else(|| Self::themed(name))
    }

    /// The icon `name` in `folder`: beside its other files, or in a theme.
    fn within(&self, folder: &str, name: &str) -> Option<Pixels> {
        let either = |path: String| {
            let mut kinds = ["svg", "png"].into_iter();
            kinds.find_map(|kind| self.file(&format!("{path}.{kind}")))
        };
        either(format!("{folder}/{name}")).or_else(|| {
            let mut sizes = Self::FOLDERS.iter().flat_map(|size| {
                ["status", "apps"].map(|kind| format!("{folder}/hicolor/{size}/{kind}/{name}"))
            });
            sizes.find_map(either)
        })
    }

    fn file(&self, path: &str) -> Option<Pixels> {
        let svg = Path::new(path).extension().is_some_and(|e| e == "svg");
        let picture = derisk_icons::decode(&self.files.read(path)?, svg, Self::SIDE)?;
        Props::pixmap(picture)
    }

    /// The icon `name` of the desktop's themes: the symbolic one, or the
    /// app's in colour.
    fn themed(name: &str) -> Option<Pixels> {
        let file = derisk_icons::find_action(name);
        let file = file.or_else(|| derisk_icons::find(name, Self::SIDE))?;
        Props::pixmap(derisk_icons::load(&file, Self::SIDE)?)
    }
}
