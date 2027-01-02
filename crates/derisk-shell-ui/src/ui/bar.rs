//! The part of the top bar the shell keeps when GPUI draws the rest: what is
//! under the bar's picture, and where the picture goes.

use derisk_settings_model::BarPosition;
use mcsapi_canvas::{Canvas, Color32, Order, Pos2, Rect, Vec2};

use super::{ShellUi, to_rect};
use crate::{motion::step_toward, wallpaper::WallpaperPainter};
use derisk_actions::conversation::Source;
use derisk_motion::StartupFrame;
use derisk_nearest::Nearest;
use derisk_shell::shell::Shell;

/// Where the bar is and how much of it shows.
pub(super) struct Bar {
    /// Where it was drawn in the last frame; `None` while it is hidden.
    pub(super) rect: Option<Rect>,
    /// The picture's tint: how far the startup has faded the bar in.
    tint: Color32,
    /// What is painted behind it, premultiplied, once it is all there.
    fill: Color32,
    /// How far an auto-hidden bar is revealed, 0 (hidden) to 1.
    revealed: f32,
    /// Whether one of its menus is open, or the keys walk it.
    busy: bool,
}

impl Default for Bar {
    fn default() -> Self {
        Self {
            rect: None,
            tint: Color32::WHITE,
            fill: Color32::BLACK,
            revealed: 1.0,
            busy: false,
        }
    }
}

impl Bar {
    /// How long, in seconds, it takes to slide in.
    const SLIDE: f32 = 0.15;

    /// Slides it in while the pointer touches its edge of the screen or is
    /// over it, and out otherwise.
    fn reveal(&mut self, canvas: &Canvas, shell: &Shell, animate: bool) {
        let output = to_rect(shell.output());
        let pointer = canvas.frame().pointer;
        let on_it = pointer.filter(|at| output.contains(*at));
        // Nothing at the edge calls it over a window that has it all.
        let edge = !shell.bars_away()
            && on_it.is_some_and(|at| match shell.bar_position() {
                BarPosition::Top => at.y <= output.top() + 1.0,
                BarPosition::Bottom => at.y >= output.bottom() - 2.0,
            });
        let over = !shell.bars_away()
            && pointer.is_some_and(|at| self.rect.is_some_and(|rect| rect.contains(at)));
        let open = shell.overview_visible() || shell.palette_visible();
        let target = if edge || over || open || self.busy {
            1.0
        } else {
            0.0
        };
        let passed = canvas.frame().step.min(0.1);
        let step = if animate { passed / Self::SLIDE } else { 1.0 };
        if step_toward(&mut self.revealed, target, step) {
            canvas.request_repaint();
        }
    }
}

impl ShellUi {
    /// Where the top bar was drawn by the last [`ShellUi::show`]; `None`
    /// while auto-hide keeps it off screen. Hosts give it the pointer there.
    #[must_use]
    pub fn bar_rect(&self) -> Option<Rect> {
        self.bar.rect
    }

    /// The tint of the bar's picture.
    #[must_use]
    pub fn bar_tint(&self) -> Color32 {
        self.bar.tint
    }

    /// The colour the bar has on `screen`, the main monitor, with this
    /// `wallpaper`; `None` when nothing shows through.
    #[must_use]
    pub fn bar_seen(&self, wallpaper: &WallpaperPainter, screen: Rect) -> Option<[u8; 3]> {
        let bar = self.bar.rect.filter(|_| self.bar.fill.a() < 255)?;
        let seen = WallpaperPainter::blend(self.bar.fill, wallpaper.under(bar, screen));
        Some([seen.r(), seen.g(), seen.b()])
    }

    /// Says whether something of the bar is in use, which keeps it on
    /// screen.
    pub fn hold_bar(&mut self, busy: bool) {
        self.bar.busy = busy;
    }

    /// How many of the agent's answers the person has not looked at yet.
    #[must_use]
    pub fn agent_unseen(&self, shell: &Shell) -> usize {
        shell
            .conversation
            .turns()
            .filter(|turn| turn.id > self.palette.seen() && turn.source == Source::Agent)
            .count()
    }

    /// Paints the translucent fill and the frost behind the bar, which GPUI
    /// cannot draw, and notes where its buttons are, for the startup
    /// animation and the tour to point at.
    pub(super) fn top_bar(&mut self, canvas: &Canvas, shell: &Shell, frame: &StartupFrame) {
        let prefs = shell.effects.top_bar;
        if (shell.bar_hides() || shell.bars_away()) && frame.done {
            self.bar.reveal(canvas, shell, self.look.animate);
        } else {
            self.bar.revealed = 1.0;
        }
        // A runtime panel is the bar.
        if shell.external_bar || self.bar.revealed <= 0.0 {
            self.bar.rect = None;
            self.overview_rect = None;
            self.search_rect = None;
            return;
        }
        let home = to_rect(shell.bar_area());
        // It slides away from its edge.
        let hidden = home.height() * (1.0 - self.bar.revealed);
        let offset = match shell.bar_position() {
            BarPosition::Top => frame.bar_offset - hidden,
            BarPosition::Bottom => hidden - frame.bar_offset,
        };
        let bar = home.translate(Vec2::new(0.0, offset));
        self.bar.rect = Some(bar);
        let opacity = self.look.top_bar * frame.shell_opacity.max(0.0);
        self.frost(bar, 0, opacity);
        // The colour GPUI paints its backdrop in, which it makes see-through.
        // The bar is lifted to the surface's for a focused window, since
        // windows have no title bars of their own.
        let fill = match shell.focused() {
            Some(_) => self.theme.surface,
            None => self.theme.background,
        };
        self.bar.fill = fill.gamma_multiply(self.look.top_bar);
        canvas
            .painter(Order::Background)
            .rect_filled(bar, 0, fill.gamma_multiply(opacity));
        let fade = frame.shell_opacity.clamp(0.0, 1.0);
        self.bar.tint = Color32::from_white_alpha((fade * 255.0).round().nearest());
        let middle = bar.center().y;
        let button = |left: f32| {
            Rect::from_center_size(
                Pos2::new(bar.left() + left + 8.0, middle),
                Vec2::new(16.0, 16.0),
            )
        };
        if let Some(dock) = shell.dock() {
            let button = |index| to_rect(dock.button(index));
            self.overview_rect = Some(button(0));
            self.search_rect = Some(Rect::from_center_size(
                button(1).center(),
                Vec2::new(16.0, 16.0),
            ));
            return;
        }
        self.overview_rect = Some(button(10.0));
        self.search_rect = prefs.shows.search.then(|| button(38.0));
    }
}
