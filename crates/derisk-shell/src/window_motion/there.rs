//! Windows that do not move as they open.

use mcsapi::WindowId;

use super::WindowMotion;

impl WindowMotion {
    /// `window`, which is new, is drawn at its frame at once: its app was
    /// ready, and nothing is left to wait for.
    pub fn there(&mut self, window: WindowId) {
        if let Some(known) = &mut self.known {
            known.insert(window);
        }
    }
}

#[cfg(test)]
mod tests {
    use mcsapi::Geometry;

    use super::*;
    use crate::{
        shell::{Mode, WindowPlacement},
        window_motion::Shown,
    };

    fn area() -> Geometry {
        Geometry::new((0, 0).into(), (1000, 600).into())
    }

    fn window() -> WindowPlacement {
        WindowPlacement {
            window: WindowId::new(1).unwrap(),
            frame: area(),
            client: area(),
            mode: Mode::Tiled,
            focused: false,
        }
    }

    /// The first frame `motion` draws with the window.
    fn first(motion: &mut WindowMotion) -> Option<Shown> {
        let shown = motion.update(100.0, &[window()], [window().window], None, area(), true);
        shown.get(&window().window).copied()
    }

    #[test]
    fn a_window_that_was_ready_is_whole_in_its_first_frame() {
        let empty = || {
            let mut motion = WindowMotion::default();
            motion.update(0.0, &[], [], None, area(), true);
            motion
        };
        assert_eq!(first(&mut empty()).unwrap().opacity, 0);
        let mut ready = empty();
        ready.there(window().window);
        assert_eq!(first(&mut ready), None);
    }
}
