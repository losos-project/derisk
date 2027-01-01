//! Where the control pill is on the screen.

use derisk_geom::geom::Rect;
use derisk_nearest::Nearest;

use crate::{EnhancedAssistanceUiState, PillPlace};

impl EnhancedAssistanceUiState {
    /// The pill's monitor.
    fn monitor(&self) -> Rect {
        let (w, h) = self.output_size;
        self.main.unwrap_or(Rect { x: 0, y: 0, w, h })
    }

    /// The pill's size and the space left for it to move in.
    fn pill_room(&self) -> ((i32, i32), (i32, i32)) {
        let monitor = self.monitor();
        let (out_w, out_h) = (monitor.w.max(320), monitor.h.max(200));
        let size = (560.min(out_w - 32).max(280), 52);
        (size, (out_w - size.0, out_h - size.1))
    }

    /// Logical rectangle of the floating control pill: where the person put
    /// it, or centred near the bottom edge of the main monitor.
    #[must_use]
    pub fn pill_rect(&self) -> Rect {
        let ((w, h), room) = self.pill_room();
        let along = |at: u16, room: i32| {
            room * i32::from(at.min(PillPlace::END)) / i32::from(PillPlace::END)
        };
        let (x, y) = self
            .pill
            .map_or((room.0 / 2, (room.1 - 20).max(12)), |place| {
                (along(place.x, room.0), along(place.y, room.1))
            });
        let monitor = self.monitor();
        Rect {
            x: monitor.x + x,
            y: monitor.y + y,
            w,
            h,
        }
    }

    /// The place that puts the pill's top left corner nearest to `x`, `y`.
    #[must_use]
    pub fn pill_place(&self, x: f32, y: f32) -> PillPlace {
        let (_, room) = self.pill_room();
        let monitor = self.monitor();
        let along = |at: f32, from: i32, room: i32| {
            let (from, room): (f32, f32) = (from.nearest(), room.max(1).nearest());
            let part = ((at - from) / room).clamp(0.0, 1.0);
            (part * f32::from(PillPlace::END)).round().nearest()
        };
        PillPlace {
            x: along(x, monitor.x, room.0),
            y: along(y, monitor.y, room.1),
        }
    }
}

#[cfg(test)]
mod tests {
    use derisk_geom::geom::Rect;

    use crate::{EnhancedAssistanceUiState, PillPlace};

    #[test]
    fn it_stays_on_the_screen_wherever_it_is_dragged() {
        let mut state = EnhancedAssistanceUiState::default();
        assert_eq!((state.pill_rect().x, state.pill_rect().y), (360, 728));
        state.pill = Some(state.pill_place(-50.0, 5000.0));
        assert_eq!(state.pill, Some(PillPlace { x: 0, y: 1000 }));
        assert_eq!((state.pill_rect().x, state.pill_rect().y), (0, 748));
        state.output_size = (1920, 1080);
        assert_eq!(state.pill_rect().y, 1028, "still at the bottom");
        state.pill = Some(state.pill_place(700.0, 300.0));
        assert!((state.pill_rect().x - 700).abs() < 2);
        // With a monitor left of the main one, it is on the main one.
        state.output_size = (3200, 1080);
        state.main = Some(Rect {
            x: 1280,
            y: 0,
            w: 1920,
            h: 1080,
        });
        state.pill = Some(state.pill_place(200.0, 300.0));
        assert_eq!(state.pill_rect().x, 1280);
    }
}
