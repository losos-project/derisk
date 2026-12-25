//! The colours a cell is drawn in.

use alacritty_terminal::{
    term::{
        cell::{Cell, Flags},
        color::{COUNT, Colors},
    },
    vte::ansi::{Color, NamedColor, Rgb},
};

/// The colour a cell names, with the shell's overrides (OSC 4, 10, 11)
/// over the theme's palette.
pub(super) fn resolve(color: Color, overrides: &Colors, palette: &[Rgb; COUNT]) -> Rgb {
    let index = match color {
        Color::Spec(rgb) => return rgb,
        Color::Named(named) => named as usize,
        Color::Indexed(i) => usize::from(i),
    };
    overrides[index].unwrap_or(palette[index])
}

/// The foreground and background a cell is drawn in.
pub(super) fn cell_colors(cell: &Cell, overrides: &Colors, palette: &[Rgb; COUNT]) -> (Rgb, Rgb) {
    let fg = match cell.fg {
        // Dim text of a named colour has its own palette entry.
        Color::Named(named) if cell.flags.contains(Flags::DIM) => {
            resolve(Color::Named(named.to_dim()), overrides, palette)
        }
        Color::Indexed(i) if cell.flags.contains(Flags::DIM) && i < 8 => resolve(
            Color::Named(NamedColor::from_index(i).to_dim()),
            overrides,
            palette,
        ),
        color => resolve(color, overrides, palette),
    };
    let bg = resolve(cell.bg, overrides, palette);
    if cell.flags.contains(Flags::INVERSE) {
        (bg, fg)
    } else {
        (fg, bg)
    }
}

/// `NamedColor`'s constructor from an ANSI index, which vte does not have.
trait FromIndex {
    fn from_index(i: u8) -> Self;
}

impl FromIndex for NamedColor {
    fn from_index(i: u8) -> Self {
        use NamedColor::{Black, Blue, Cyan, Green, Magenta, Red, White, Yellow};
        [Black, Red, Green, Yellow, Blue, Magenta, Cyan, White][usize::from(i & 7)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_swaps_and_dim_uses_the_dim_palette() {
        let palette = crate::theme::Look::from_theme(&mcsapi_theme::Theme::dark()).palette();
        let overrides = Colors::default();
        let mut c = Cell {
            fg: Color::Named(NamedColor::Red),
            ..Cell::default()
        };
        assert_eq!(
            cell_colors(&c, &overrides, &palette),
            (palette[1], palette[257])
        );
        c.flags = Flags::INVERSE;
        assert_eq!(
            cell_colors(&c, &overrides, &palette),
            (palette[257], palette[1])
        );
        c.flags = Flags::DIM;
        assert_eq!(
            cell_colors(&c, &overrides, &palette).0,
            palette[NamedColor::DimRed as usize]
        );
    }

    #[test]
    fn shell_overrides_win_over_the_palette() {
        let palette = [Rgb::default(); COUNT];
        let mut overrides = Colors::default();
        overrides[NamedColor::Background] = Some(Rgb { r: 1, g: 2, b: 3 });
        let bg = resolve(Color::Named(NamedColor::Background), &overrides, &palette);
        assert_eq!(bg, Rgb { r: 1, g: 2, b: 3 });
    }
}
