//! The few shapes the arrival animation is drawn with.

use std::f32::consts::{FRAC_PI_2, TAU};

use gpui::{
    Bounds, Corners, Hsla, PathBuilder, Pixels, Point, Window, fill, linear_color_stop,
    linear_gradient, point, px, size,
};

/// Paints shapes into a window in one colour at a time.
pub struct Brush<'a> {
    window: &'a mut Window,
}

impl<'a> Brush<'a> {
    /// How many corners a drawn circle has.
    const STEPS: u16 = 96;

    /// A brush over `window`.
    pub fn new(window: &'a mut Window) -> Self {
        Self { window }
    }

    /// A rectangle `width` by `height` around `center`, its corners
    /// rounded by `radius`.
    pub fn rounded(
        &mut self,
        center: Point<Pixels>,
        width: f32,
        height: f32,
        radius: f32,
        color: Hsla,
    ) {
        let bounds = Bounds::centered_at(center, size(px(width), px(height)));
        self.window
            .paint_quad(fill(bounds, color).corner_radii(Corners::all(px(radius))));
    }

    /// The whole of `bounds`.
    pub fn cover(&mut self, bounds: Bounds<Pixels>, color: Hsla) {
        self.window.paint_quad(fill(bounds, color));
    }

    /// `bounds` filled from `top` down to `bottom`.
    pub fn gradient(&mut self, bounds: Bounds<Pixels>, top: Hsla, bottom: Hsla) {
        let fill = linear_gradient(
            180.0,
            linear_color_stop(top, 0.0),
            linear_color_stop(bottom, 1.0),
        );
        self.window.paint_quad(gpui::fill(bounds, fill));
    }

    /// A filled circle.
    pub fn disc(&mut self, center: Point<Pixels>, radius: f32, color: Hsla) {
        self.rounded(center, radius * 2.0, radius * 2.0, radius, color);
    }

    /// The outline of a circle: `sweep` of the way round it (1 is all of
    /// it), clockwise from twelve o'clock.
    pub fn ring(
        &mut self,
        center: Point<Pixels>,
        radius: f32,
        width: f32,
        sweep: f32,
        color: Hsla,
    ) {
        let steps = Self::STEPS;
        let mut path = PathBuilder::stroke(px(width));
        for step in 0..=steps {
            let turn = sweep.clamp(0.0, 1.0) * TAU * f32::from(step) / f32::from(steps);
            let angle = turn - FRAC_PI_2;
            let at = point(
                center.x + px(radius * angle.cos()),
                center.y + px(radius * angle.sin()),
            );
            if step == 0 {
                path.move_to(at);
            } else {
                path.line_to(at);
            }
        }
        if let Ok(path) = path.build() {
            self.window.paint_path(path, color);
        }
    }
}
