//! Which plugins derisk bundles, by kind and in the order they are asked.

/// An enum of bundled plugins, `ALL` in order, each variant naming its
/// package's last part.
macro_rules! plugins {
    ($(#[$doc:meta])* enum $set:ident { $($plugin:ident => $name:literal,)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy)]
        enum $set {
            $($plugin,)*
        }

        impl $set {
            const ALL: &[Self] = &[$(Self::$plugin,)*];

            fn name(self) -> &'static str {
                match self {
                    $(Self::$plugin => $name,)*
                }
            }
        }
    };
}

plugins! {
    /// The bundled palette plugins, in the order the palette asks them. Each
    /// is the package `palette-<name>` under `plugins/palette/<name>`.
    enum Palette {
        Apps => "apps",
        Windows => "windows",
        Menus => "menus",
        Commands => "commands",
        Workspaces => "workspaces",
        Session => "session",
        Power => "power",
        System => "system",
        Notifications => "notifications",
        Browser => "browser",
        Machines => "machines",
        Files => "files",
        Boxes => "boxes",
        Assistant => "assistant",
        Agent => "agent",
        Web => "web",
    }
}

plugins! {
    /// The bundled widget plugins, in the order the overview shows their
    /// cards. Each is the package `widget-<name>` under
    /// `plugins/widgets/<name>`.
    enum Widget {
        Clock => "clock",
        Suggestions => "suggestions",
        Services => "services",
        Calendar => "calendar",
        Battery => "battery",
        Notes => "notes",
        Programs => "programs",
    }
}

/// A kind of bundled plugin. Its packages are `<prefix>-<name>`, and
/// `bundled.rs` lists its components under `constant`.
#[derive(Clone, Copy)]
pub(super) enum Set {
    Palette,
    Widget,
}

impl Set {
    pub(super) const ALL: [Self; 2] = [Self::Palette, Self::Widget];

    pub(super) fn prefix(self) -> &'static str {
        match self {
            Self::Palette => "palette",
            Self::Widget => "widget",
        }
    }

    /// The set's plugin names, in order.
    fn names(self) -> Box<dyn Iterator<Item = &'static str>> {
        match self {
            Self::Palette => Box::new(Palette::ALL.iter().map(|plugin| plugin.name())),
            Self::Widget => Box::new(Widget::ALL.iter().map(|plugin| plugin.name())),
        }
    }

    pub(super) fn constant(self) -> &'static str {
        match self {
            Self::Palette => "PALETTE",
            Self::Widget => "WIDGETS",
        }
    }

    /// The set's packages, `<prefix>-<name>`, in order.
    pub(super) fn packages(self) -> impl Iterator<Item = (&'static str, String)> {
        self.names()
            .map(move |name| (name, format!("{}-{name}", self.prefix())))
    }
}
