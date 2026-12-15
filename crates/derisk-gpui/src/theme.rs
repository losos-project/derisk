//! The desktop theme the windows draw with.

use gpui::{App, Global};
use mcsapi_components_gpui::Tokens;
use mcsapi_theme::Theme;

/// The desktop theme the windows draw with, beside the component [`Tokens`]
/// derived from it: views read fonts from here.
pub struct DesktopTheme(pub Theme);

impl Global for DesktopTheme {}

/// Makes `theme` the one every window draws with and redraws them.
pub fn install(theme: Theme, cx: &mut App) {
    Tokens::from_spec(&theme).install(cx);
    cx.set_global(DesktopTheme(theme));
    cx.refresh_windows();
}
