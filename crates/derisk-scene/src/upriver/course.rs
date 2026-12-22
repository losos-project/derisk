//! The river's line across the map.

use std::fmt::Write as _;

/// The line, through points from the top of the map to its foot, always
/// running straight down through each.
#[derive(Clone, Debug)]
pub struct Course {
    points: Vec<(f32, f32)>,
}

impl Course {
    pub fn new(points: Vec<(f32, f32)>) -> Self {
        Self { points }
    }

    /// The line as an SVG path.
    pub fn path(&self) -> String {
        let (x, y) = self.points[0];
        let mut d = format!("M{x} {y}");
        for pair in self.points.windows(2) {
            let ((px, py), (x, y)) = (pair[0], pair[1]);
            let half = f32::midpoint(y, py);
            let _ = write!(d, "C{px} {half} {x} {half} {x} {y}");
        }
        d
    }

    /// Where the line is across the map, at `y`.
    pub fn x(&self, y: f32) -> f32 {
        let i = self
            .points
            .windows(2)
            .position(|pair| y <= pair[1].1)
            .unwrap_or(self.points.len() - 2);
        let ((px, py), (x, foot)) = (self.points[i], self.points[i + 1]);
        let down = ((y - py) / (foot - py)).clamp(0.0, 1.0);
        // How far along the curve that is: its y only ever grows.
        let (mut from, mut to) = (0.0_f32, 1.0_f32);
        for _ in 0..16 {
            let t = f32::midpoint(from, to);
            if 1.5 * t - 1.5 * t * t + t * t * t < down {
                from = t;
            } else {
                to = t;
            }
        }
        px + (x - px) * from * from * (3.0 - 2.0 * from)
    }

    /// Which way it runs at `y`, in radians: a quarter turn is straight down.
    pub fn angle(&self, y: f32, reach: f32) -> f32 {
        (2.0 * reach).atan2(self.x(y + reach) - self.x(y - reach))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_runs_through_its_points_and_straight_down_there() {
        let course = Course::new(vec![(10.0, 0.0), (50.0, 100.0), (30.0, 300.0)]);
        assert!((course.x(0.0) - 10.0).abs() < 0.1);
        assert!((course.x(100.0) - 50.0).abs() < 0.1);
        assert!((course.x(50.0) - 30.0).abs() < 0.1);
        assert!((course.x(900.0) - 30.0).abs() < 0.1);
        let down = std::f32::consts::FRAC_PI_2;
        assert!((course.angle(100.0, 2.0) - down).abs() < 0.1);
    }
}
