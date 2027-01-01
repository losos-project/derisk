//! Painting the dock, and the app's actions rising out of it.

use derisk_motion::{ease, f};
use derisk_nearest::Nearest;
use derisk_shell_ui::{motion, ui::to_rect};
use mcsapi_compositor::{
    GpuiPicture,
    canvas::{Canvas, Color32, Id, Order, Pos2, Rect, Vec2},
};

use crate::{
    Session,
    chrome_bar::input::{Placed, Pointer},
};

impl Session {
    /// Shows the dock on a narrow screen. Called with the chrome, every
    /// frame, after what it stays over: the overview and the palette.
    pub(crate) fn dock_chrome(&mut self, canvas: &Canvas) {
        if !self.shell.actions_open() {
            // Those of a window that lost the focus do not come back with it.
            self.shell.open_actions(false);
        }
        self.dock_ask();
        let (Some(dock), Some(place)) = (&self.dock.shown, self.shell.dock()) else {
            return;
        };
        let (open, folded) = (dock.is_open(), dock.sizes().folded());
        let screen = to_rect(self.shell.output());
        let Some(picture) = self.dock.link.picture().cloned() else {
            return;
        };
        // How much of what is over the folded dock has risen by now.
        let over = (picture.size.y - folded).max(0.0);
        let goal = if open { over } else { 0.0 };
        let id = Id::new("derisk-dock-rise");
        let risen = motion::tween(canvas, id, goal, f(14), ease::OUT).min(over);
        if open && Self::dock_backdrop(canvas, screen, risen / over.max(1.0)) {
            self.shell.open_actions(false);
            self.redraw = true;
        }
        let fixed = if dock.is_standing() {
            folded
        } else {
            place.buttons().nearest()
        };
        let rect = Self::dock_paint(canvas, screen, &picture, fixed, over - risen);
        let owns = canvas
            .sense(Id::new("derisk-dock"), Order::Foreground, rect)
            .owns();
        let mut pointer = Pointer::of(&canvas.frame());
        pointer.at = pointer.at.filter(|_| owns);
        let whole = Pos2::new(screen.left(), screen.bottom() - picture.size.y);
        let placed = Placed {
            window: picture.window,
            rect: Rect::from_min_size(whole, picture.size),
            grab: false,
        };
        let scale = canvas.scale();
        self.dock.link.point(scale, placed, &pointer);
        self.edge_chrome(canvas);
    }

    /// Dims the window under the actions. Returns whether that was pressed,
    /// which folds them.
    fn dock_backdrop(canvas: &Canvas, screen: Rect, risen: f32) -> bool {
        let black = Color32::from_black_alpha(110).gamma_multiply(risen);
        let painter = canvas.painter(Order::Foreground);
        painter.rect_filled(screen, 0, black);
        let id = Id::new("derisk-dock-backdrop");
        canvas.sense(id, Order::Foreground, screen).clicked
    }
}

impl Session {
    /// Paints what GPUI drew: the part that stays, `fixed` high, at the bottom
    /// of `screen`, and the rest over it, `hidden` of which has not risen from
    /// behind it yet. Returns where it all is.
    fn dock_paint(
        canvas: &Canvas,
        screen: Rect,
        picture: &GpuiPicture,
        fixed: f32,
        hidden: f32,
    ) -> Rect {
        let size = picture.size;
        let upper = (size.y - fixed - hidden).max(0.0);
        let painter = canvas.painter(Order::Foreground);
        let part = |top: f32, from: f32, height: f32| {
            let rect =
                Rect::from_min_size(Pos2::new(screen.left(), top), Vec2::new(size.x, height));
            let uv = Rect::from_min_max(
                Pos2::new(0.0, from / size.y),
                Pos2::new(1.0, (from + height) / size.y),
            );
            painter.image(picture.texture, rect, uv, Color32::WHITE);
            rect
        };
        let bottom = screen.bottom() - fixed;
        let above = part(bottom - upper, 0.0, upper);
        let below = part(bottom, size.y - fixed, fixed);
        Rect::from_min_max(above.min, below.max)
    }
}
