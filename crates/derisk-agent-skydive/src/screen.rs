//! Places on the screen as a model says them: 0 to 1000 across its width and
//! its height, whatever its size.

use derisk_nearest::Nearest;
use serde_json::{Value, json};

use crate::events::ScreenshotFrame;

/// The size of the screen a model is looking at, in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Screen {
    /// Its width.
    pub width: u32,
    /// Its height.
    pub height: u32,
}

impl Screen {
    const SCALE: f64 = 1000.0;

    /// The one `frame` was taken of.
    #[must_use]
    pub fn of(frame: &ScreenshotFrame) -> Self {
        Self {
            width: frame.width,
            height: frame.height,
        }
    }

    fn side(self, key: &str) -> Option<f64> {
        match key {
            "x" | "dx" | "from_x" | "to_x" | "width" | "radius" => Some(f64::from(self.width)),
            "y" | "dy" | "from_y" | "to_y" | "height" => Some(f64::from(self.height)),
            _ => None,
        }
    }

    /// Turns every place and size in a model's reply into pixels.
    pub fn place(self, reply: &mut Value) {
        match reply {
            Value::Array(all) => all.iter_mut().for_each(|one| self.place(one)),
            Value::Object(fields) => {
                for (key, value) in fields {
                    if let (Some(side), Some(at)) = (self.side(key), value.as_f64()) {
                        let pixels: i64 = (at * side / Self::SCALE).round().nearest();
                        *value = json!(pixels);
                    } else {
                        self.place(value);
                    }
                }
            }
            _ => {}
        }
    }

    /// Where the point `x`, `y` is to the model.
    #[must_use]
    pub fn say(self, x: f64, y: f64) -> String {
        let on = |at: f64, side: u32| (at * Self::SCALE / f64::from(side.max(1))).round();
        format!("{},{}", on(x, self.width), on(y, self.height))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::Screen;

    #[test]
    fn a_reply_is_placed_on_the_screen() {
        let mut reply = json!({"steps": [
            {"step": "click", "x": 500, "y": 1000},
            {"step": "overlay_set", "primitives": [{"kind": "circle", "x": 10, "y": 20, "radius": 15}]},
        ]});
        let screen = Screen {
            width: 2000,
            height: 1000,
        };
        screen.place(&mut reply);
        assert_eq!(
            reply,
            json!({"steps": [
                {"step": "click", "x": 1000, "y": 1000},
                {"step": "overlay_set", "primitives": [{"kind": "circle", "x": 20, "y": 20, "radius": 30}]},
            ]})
        );
        assert_eq!(screen.say(1000.0, 250.0), "500,250");
    }
}
