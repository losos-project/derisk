//! The palette `alacritty_terminal` indexes a cell's colour by.

use alacritty_terminal::{term::color::COUNT, vte::ansi::Rgb};
use mcsapi_theme::Scheme;

use super::Look;

/// The ANSI colours on a dark background: the slate, green, amber, blue and
/// violet of the LosOS web interface, bright variants a step lighter.
const DARK: [u32; 16] = [
    0x1e2832, 0xdc2626, 0x22c55e, 0xeab308, 0x3b82f6, 0xa855f7, 0x48b3c0, 0xcbd5e1, 0x475569,
    0xf87171, 0x4ade80, 0xfacc15, 0x60a5fa, 0xc084fc, 0x67e8f9, 0xf8fafc,
];

/// The same hues a step darker, so each stays legible on a light page.
const LIGHT: [u32; 16] = [
    0x1e293b, 0xdc2626, 0x15803d, 0xa16207, 0x1d4ed8, 0x7e22ce, 0x0e7490, 0x94a3b8, 0x64748b,
    0xb91c1c, 0x16a34a, 0xca8a04, 0x2563eb, 0x9333ea, 0x0891b2, 0xcbd5e1,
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
        for (slot, value) in colors.iter_mut().zip(ansi) {
            *slot = hex(value);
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

fn hex(value: u32) -> Rgb {
    Rgb {
        r: (value >> 16) as u8,
        g: (value >> 8) as u8,
        b: value as u8,
    }
}

fn dim(color: Rgb) -> Rgb {
    let d = |v: u8| (u16::from(v) * 2 / 3) as u8;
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
