//! Clamping helpers keeping overlay primitives within an output frame.

use crate::primitives::OverlayPrimitive;

impl OverlayPrimitive {
    /// Clamps coordinates and dimensions so the annotation stays inside an
    /// output of `width` by `height` logical pixels.
    #[must_use]
    pub fn clamp_to_output(self, width: f32, height: f32) -> Self {
        let w = width.max(1.0);
        let h = height.max(1.0);
        match self {
            Self::Circle {
                x,
                y,
                radius,
                color,
                label,
            } => Self::Circle {
                x: x.clamp(0.0, w),
                y: y.clamp(0.0, h),
                radius: radius.clamp(4.0, w.max(h)),
                color,
                label,
            },
            Self::RectHighlight {
                x,
                y,
                width: rw,
                height: rh,
                color,
                label,
            } => {
                let cx = x.clamp(0.0, w - 1.0);
                let cy = y.clamp(0.0, h - 1.0);
                Self::RectHighlight {
                    x: cx,
                    y: cy,
                    width: rw.clamp(1.0, (w - cx).max(1.0)),
                    height: rh.clamp(1.0, (h - cy).max(1.0)),
                    color,
                    label,
                }
            }
            Self::Arrow {
                from_x,
                from_y,
                to_x,
                to_y,
                color,
                label,
            } => Self::Arrow {
                from_x: from_x.clamp(0.0, w),
                from_y: from_y.clamp(0.0, h),
                to_x: to_x.clamp(0.0, w),
                to_y: to_y.clamp(0.0, h),
                color,
                label,
            },
            Self::Spotlight {
                x,
                y,
                width: rw,
                height: rh,
                dim_alpha,
            } => {
                let cx = x.clamp(0.0, w - 1.0);
                let cy = y.clamp(0.0, h - 1.0);
                Self::Spotlight {
                    x: cx,
                    y: cy,
                    width: rw.clamp(1.0, (w - cx).max(1.0)),
                    height: rh.clamp(1.0, (h - cy).max(1.0)),
                    dim_alpha,
                }
            }
            Self::TextCard {
                x,
                y,
                text,
                bg,
                fg,
                max_width,
            } => Self::TextCard {
                x: x.clamp(0.0, (w - 80.0).max(0.0)),
                y: y.clamp(0.0, (h - 32.0).max(0.0)),
                text,
                bg,
                fg,
                max_width: max_width.map(|mw| mw.clamp(80.0, w)),
            },
        }
    }
}
