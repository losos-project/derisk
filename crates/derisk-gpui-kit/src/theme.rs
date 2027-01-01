//! The desktop theme the windows draw with.

use gpui::{App, Global};
use mcsapi_components_gpui::{HanFonts, install_theme};
use mcsapi_theme::{HanShapes, Theme};

/// The desktop theme the windows draw with, beside the components' colours
/// derived from it: views read fonts from here.
pub struct DesktopTheme(pub Theme);

impl Global for DesktopTheme {}

impl DesktopTheme {
    /// `family`, or Inter where it is not installed, as on a desktop other
    /// than LosOS: the default, Slop Sans, is made from it.
    fn interface(family: String, names: &[String]) -> String {
        let has = |family: &str| names.iter().any(|name| name == family);
        if has(&family) || !has("Inter") {
            return family;
        }
        "Inter".to_owned()
    }

    /// `family`, or its Nerd Font build when only that is installed, as on
    /// LosOS: the same letters under another name, which GPUI would not find.
    fn installed(family: &str, names: &[String]) -> String {
        let nerd = [
            format!("{family} Nerd Font"),
            format!("{family} Nerd Font Mono"),
        ];
        let has = |family: &str| names.iter().any(|name| name == family);
        let nerd = nerd.into_iter().find(|name| has(name));
        nerd.filter(|_| !has(family))
            .unwrap_or_else(|| family.to_owned())
    }
}

/// Makes `theme` the one every window draws with and redraws them. Chinese
/// characters get the shapes of the session's language, unless an app has
/// chosen a language itself.
pub fn install(mut theme: Theme, cx: &mut App) {
    let names = cx.text_system().all_font_names();
    let fonts = &mut theme.fonts;
    fonts.sans = DesktopTheme::interface(fonts.sans.clone(), &names);
    fonts.monospace = DesktopTheme::installed(&fonts.monospace, &names);
    install_theme(&theme, cx);
    cx.set_global(DesktopTheme(theme));
    if !cx.has_global::<HanFonts>() {
        HanFonts::install(HanShapes::of_session(), cx);
    }
    cx.refresh_windows();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inter_stands_in_for_an_interface_font_that_is_missing() {
        let names = |names: &[&str]| names.iter().map(ToString::to_string).collect::<Vec<_>>();
        let interface =
            |installed: &[&str]| DesktopTheme::interface("Slop Sans".to_owned(), &names(installed));
        assert_eq!(interface(&["Inter", "Slop Sans"]), "Slop Sans");
        assert_eq!(interface(&["DejaVu Sans", "Inter"]), "Inter");
        assert_eq!(interface(&["DejaVu Sans"]), "Slop Sans");
    }

    #[test]
    fn a_nerd_font_stands_in_for_the_family_it_was_built_from() {
        let names = |names: &[&str]| names.iter().map(ToString::to_string).collect::<Vec<_>>();
        let nerd = names(&["Hack Nerd Font", "Inter"]);
        assert_eq!(DesktopTheme::installed("Hack", &nerd), "Hack Nerd Font");
        let both = names(&["Hack", "Hack Nerd Font"]);
        assert_eq!(DesktopTheme::installed("Hack", &both), "Hack");
        assert_eq!(DesktopTheme::installed("Hack", &names(&["Inter"])), "Hack");
    }
}
