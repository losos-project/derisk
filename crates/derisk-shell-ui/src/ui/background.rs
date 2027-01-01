//! derisk's own wallpaper: a gradient, a glow and the system's logo.

use derisk_nearest::Nearest;
use derisk_settings_model::Fit;
use mcsapi_canvas::{Color32, Mesh, Painter, Pos2, Rect, Stroke, TextureHandle, Theme, Vec2};

use crate::wallpaper::{WallpaperPainter, placement};

/// Paints the desktop wallpaper: a vertical gradient with a soft accent glow
/// and in the lower right corner the system's `logo`, or derisk's mark
/// without one.
pub fn paint_wallpaper(
    painter: &Painter,
    screen: Rect,
    theme: &Theme,
    (logo, floor): (Option<&TextureHandle>, f32),
) {
    let [top, bottom] = WallpaperPainter::GRADIENT;
    let mut mesh = Mesh::default();
    mesh.colored_vertex(screen.min, top);
    mesh.colored_vertex(screen.right_top(), top);
    mesh.colored_vertex(screen.left_bottom(), bottom);
    mesh.colored_vertex(screen.max, bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    painter.mesh(mesh);
    painter.mesh(glow_mesh(screen, theme.accent));
    let mark = Pos2::new(screen.max.x, floor) - Vec2::new(64.0, 56.0);
    if let Some(logo) = logo {
        let room = Rect::from_center_size(mark, Vec2::splat(WallpaperPainter::logo_side()));
        let (place, uv) = placement(Fit::Fit, logo.size(), room);
        painter.image(logo.id(), place, uv, Color32::WHITE);
        return;
    }
    painter.circle_filled(mark, 18.0, theme.accent.gamma_multiply(0.35));
    // The mark's d: its bowl, and its stem on the right.
    let ink = Stroke::new(1.5, theme.background.gamma_multiply(0.9));
    painter.circle_stroke(mark + Vec2::new(-0.5, 3.0), 4.0, ink);
    let stem = mark + Vec2::new(4.5, 0.0);
    let half = Vec2::new(0.0, 8.0);
    painter.line(vec![stem - half, stem + half], ink);
}

/// The wallpaper's glow: twelve faint accent circles, each smaller than the
/// last, around a point right of and below the centre. Painted as twelve
/// circles it covered the screen almost three times over every frame, more
/// than everything else on an idle desktop together, so it is one mesh of
/// rings instead, each ring the colour those circles stacked to there, and
/// every pixel is drawn once.
fn glow_mesh(screen: Rect, accent: Color32) -> Mesh {
    const CIRCLES: u8 = 12;
    const SEGMENTS: u8 = 128;
    let glow = screen.center() + Vec2::new(screen.width() * 0.22, screen.height() * 0.18);
    let radius = |i: u8| screen.height() * (0.55 - f32::from(i) * 0.04);
    let layer = accent.gamma_multiply(0.012);
    let alpha = f32::from(layer.a()) / 255.0;
    // `layers` of the premultiplied colour blended over each other are the
    // colour times 1 + (1 - a) + (1 - a)² + ... for that many terms.
    let stacked = |layers: u8| {
        let gain = if alpha > 0.0 {
            (1.0 - (1.0 - alpha).powi(i32::from(layers))) / alpha
        } else {
            f32::from(layers)
        };
        let [r, g, b, a] = layer
            .to_array()
            .map(|c| (f32::from(c) * gain).round().nearest());
        Color32::from_rgba_premultiplied(r, g, b, a)
    };
    let point = |r: f32, k: u8| {
        let t = f32::from(k) / f32::from(SEGMENTS) * std::f32::consts::TAU;
        glow + Vec2::new(t.cos(), t.sin()) * r
    };
    let mut mesh = Mesh::default();
    for i in 0..CIRCLES {
        let color = stacked(i + 1);
        let outer = radius(i);
        // The innermost circle is a disc; the rest are rings out to the
        // next circle in.
        let inner = (i + 1 < CIRCLES).then(|| radius(i + 1));
        let base: u32 = mesh.vertices.len().nearest();
        if let Some(inner) = inner {
            for k in 0..SEGMENTS {
                mesh.colored_vertex(point(outer, k), color);
                mesh.colored_vertex(point(inner, k), color);
            }
            for k in 0..u32::from(SEGMENTS) {
                let next = (k + 1) % u32::from(SEGMENTS);
                let (o, n) = (base + 2 * k, base + 2 * next);
                mesh.add_triangle(o, o + 1, n);
                mesh.add_triangle(o + 1, n + 1, n);
            }
        } else {
            mesh.colored_vertex(glow, color);
            for k in 0..SEGMENTS {
                mesh.colored_vertex(point(outer, k), color);
            }
            for k in 0..u32::from(SEGMENTS) {
                let next = (k + 1) % u32::from(SEGMENTS);
                mesh.add_triangle(base, base + 1 + k, base + 1 + next);
            }
        }
    }
    mesh
}
