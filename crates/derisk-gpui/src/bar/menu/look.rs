//! What a menu is drawn with: egui's default popup colours for the theme's
//! scheme, which the shell's own menus used.

use gpui::{App, Hsla, Rgba};
use mcsapi_theme::Scheme;

use crate::theme::DesktopTheme;

/// A menu's colours.
#[derive(Clone, Copy)]
pub struct MenuLook {
    /// The popup's fill.
    pub fill: Hsla,
    /// Its outline, and the separators.
    pub line: Hsla,
    /// A row's text.
    pub ink: Hsla,
    /// A row's shortcut, and a disabled row.
    pub weak: Hsla,
    /// The row under the pointer.
    pub hover: Hsla,
    /// The text of the row under the pointer.
    pub hover_ink: Hsla,
}

impl MenuLook {
    /// The colours for the desktop theme's scheme.
    pub fn of(cx: &App) -> Self {
        Self::new(
            cx.try_global::<DesktopTheme>()
                .map_or(Scheme::Dark, |theme| theme.0.scheme),
        )
    }

    /// The colours for `scheme`.
    pub fn new(scheme: Scheme) -> Self {
        let grey = |level: u8| -> Hsla {
            let value = f32::from(level) / 255.0;
            Rgba {
                r: value,
                g: value,
                b: value,
                a: 1.0,
            }
            .into()
        };
        match scheme {
            Scheme::Dark => Self {
                fill: grey(27),
                line: grey(60),
                ink: grey(180),
                weak: grey(110),
                hover: grey(70),
                hover_ink: grey(255),
            },
            Scheme::Light => Self {
                fill: grey(248),
                line: grey(190),
                ink: grey(60),
                weak: grey(130),
                hover: grey(220),
                hover_ink: grey(0),
            },
        }
    }
}
