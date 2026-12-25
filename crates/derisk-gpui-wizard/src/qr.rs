//! A QR code, for a key or an address to read from another device.

use derisk_nearest::Nearest;
use gpui::{Bounds, IntoElement, Styled, canvas, fill, point, px, rgb, size};
use qrcode::{Color, QrCode};

/// `code` drawn `side` pixels wide: dark modules on white, with the quiet
/// zone scanners need, whatever the theme. It never shrinks: what is left
/// of one cannot be read.
#[must_use]
pub fn qr(code: &QrCode, side: f32) -> impl IntoElement {
    let width = code.width();
    let modules = code.to_colors();
    // The quiet zone, four modules each side, which cameras like.
    let across: f32 = (width + 8).nearest();
    let unit = side / across;
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            window.paint_quad(fill(bounds, rgb(0x00ff_ffff)));
            for (i, module) in modules.iter().enumerate() {
                if *module != Color::Dark {
                    continue;
                }
                let [x, y]: [f32; 2] = [i % width, i / width].map(Nearest::nearest);
                let cell = Bounds::new(
                    bounds.origin + point(px((x + 4.0) * unit), px((y + 4.0) * unit)),
                    size(px(unit), px(unit)),
                );
                window.paint_quad(fill(cell, rgb(0x0000_0000)));
            }
        },
    )
    .w(px(side))
    .h(px(side))
    .flex_none()
}
