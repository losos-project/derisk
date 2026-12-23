//! How close the picture is.

/// How large a picture is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Zoom {
    /// All of it in the window, and never larger than it is.
    #[default]
    Fit,
    /// This many screen pixels for each of its own.
    Scale(f32),
}

impl Zoom {
    /// The picture's own size.
    pub const ACTUAL: Self = Self::Scale(1.0);
    /// How much closer one step is.
    const STEP: f32 = 1.25;
    /// The furthest and the closest a step goes.
    const RANGE: [f32; 2] = [0.05, 16.0];

    /// Screen pixels for each of the picture's, for a picture of size
    /// `picture` in a window with `room` for it, both in screen pixels.
    #[must_use]
    pub fn scale(self, picture: [f32; 2], room: [f32; 2]) -> f32 {
        match self {
            Self::Scale(scale) => scale,
            Self::Fit => {
                let [across, down] = [0, 1].map(|axis| room[axis] / picture[axis].max(1.0));
                across.min(down).min(1.0)
            }
        }
    }

    /// This many steps closer than `scale`, or further for a negative number.
    /// A step that passes the actual size stops there.
    #[must_use]
    pub fn stepped(scale: f32, steps: f32) -> Self {
        let [furthest, closest] = Self::RANGE;
        let next = scale * Self::STEP.powf(steps);
        // Rounding leaves a scale that stepped back to 1 a hair off it.
        let passes = (scale - 1.0) * (next - 1.0) < 0.0 && (scale - 1.0).abs() > 0.001;
        if passes {
            return Self::ACTUAL;
        }
        // A picture that only fits below the range must not jump closer.
        Self::Scale(next.clamp(furthest.min(scale), closest.max(scale)))
    }

    /// `scale` as a percentage, as the window says it.
    #[must_use]
    pub fn percent(scale: f32) -> String {
        format!("{:.0}%", scale * 100.0)
    }
}
