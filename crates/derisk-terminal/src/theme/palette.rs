//! The palette `alacritty_terminal` indexes a cell's colour by.

use alacritty_terminal::{term::color::COUNT, vte::ansi::Rgb};
use derisk_nearest::Nearest;
use mcsapi_theme::Scheme;

use super::Look;

/// The ANSI colours on a dark background: the slate, green, amber, blue and
/// violet of the LosOS web interface, bright variants a step lighter.
const DARK: [[u8; 3]; 16] = [
    [0x1e, 0x28, 0x32],
    [0xdc, 0x26, 0x26],
    [0x22, 0xc5, 0x5e],
    [0xea, 0xb3, 0x08],
    [0x3b, 0x82, 0xf6],
    [0xa8, 0x55, 0xf7],
    [0x48, 0xb3, 0xc0],
    [0xcb, 0xd5, 0xe1],
    [0x47, 0x55, 0x69],
    [0xf8, 0x71, 0x71],
    [0x4a, 0xde, 0x80],
    [0xfa, 0xcc, 0x15],
    [0x60, 0xa5, 0xfa],
    [0xc0, 0x84, 0xfc],
    [0x67, 0xe8, 0xf9],
    [0xf8, 0xfa, 0xfc],
];

/// The same hues a step darker, so each stays legible on a light page.
const LIGHT: [[u8; 3]; 16] = [
    [0x1e, 0x29, 0x3b],
    [0xdc, 0x26, 0x26],
    [0x15, 0x80, 0x3d],
    [0xa1, 0x62, 0x07],
    [0x1d, 0x4e, 0xd8],
    [0x7e, 0x22, 0xce],
    [0x0e, 0x74, 0x90],
    [0x94, 0xa3, 0xb8],
    [0x64, 0x74, 0x8b],
    [0xb9, 0x1c, 0x1c],
    [0x16, 0xa3, 0x4a],
    [0xca, 0x8a, 0x04],
    [0x25, 0x63, 0xeb],
    [0x93, 0x33, 0xea],
    [0x08, 0x91, 0xb2],
    [0xcb, 0xd5, 0xe1],
];

impl Look {
    /// The 269 colours `alacritty_terminal` indexes cells by: the sixteen ANSI
    /// colours, the 6×6×6 cube and grey ramp xterm defines, then the
    /// foreground, background, cursor and dim variants.
    #[must_use]
    pub fn palette(&self) -> [Rgb; COUNT] {
        let mut colors = [Rgb::default(); COUNT];
        let ansi = match self.scheme {
            Scheme::Dark => DARK,
            Scheme::Light => LIGHT,
        };
        for (slot, [r, g, b]) in colors.iter_mut().zip(ansi) {
            *slot = Rgb { r, g, b };
        }
        colors[1] = self.destructive;
        colors[6] = self.accent;
        for r in 0..6u8 {
            for g in 0..6u8 {
                for b in 0..6u8 {
                    let level = |v: u8| if v == 0 { 0 } else { v * 40 + 55 };
                    colors[16 + usize::from(r * 36 + g * 6 + b)] = Rgb {
                        r: level(r),
                        g: level(g),
                        b: level(b),
                    };
                }
            }
        }
        for i in 0..24u8 {
            let v = 8 + i * 10;
            colors[232 + usize::from(i)] = Rgb { r: v, g: v, b: v };
        }
        colors[256] = self.foreground;
        colors[257] = self.background;
        colors[258] = self.accent;
        // Dim black through dim white, as alacritty derives them: two thirds
        // of the normal colour.
        for i in 0..8 {
            colors[259 + i] = dim(colors[i]);
        }
        colors[267] = self.foreground;
        colors[268] = dim(self.foreground);
        colors
    }
}

fn dim(color: Rgb) -> Rgb {
    let d = |v: u8| (u16::from(v) * 2 / 3).nearest();
    Rgb {
        r: d(color.r),
        g: d(color.g),
        b: d(color.b),
    }
}

#[cfg(test)]
mod tests {
    use mcsapi_theme::Theme;

    use super::*;

    #[test]
    fn palette_has_xterm_cube_and_theme_colors() {
        let look = Look::from_theme(&Theme::dark());
        let colors = look.palette();
        assert_eq!(colors[16], Rgb { r: 0, g: 0, b: 0 });
        assert_eq!(
            colors[231],
            Rgb {
                r: 255,
                g: 255,
                b: 255
            }
        );
        assert_eq!(colors[232], Rgb { r: 8, g: 8, b: 8 });
        assert_eq!(colors[256], look.foreground);
        assert_eq!(colors[257], look.background);
        assert_eq!(colors[6], look.accent);
    }
}
