//! The top bar when GPUI draws it: the shell paints what is under the
//! bar's picture and works out where the picture goes.

use super::{
    ShellUi,
    egui::{Color32, Rect, Ui, pos2, vec2},
};
use crate::{animation::StartupFrame, conversation::Source, shell::Shell};

/// Where the GPUI bar is and how much of it shows.
pub(super) struct GpuiBar {
    /// The bar's strip at rest, when GPUI draws it.
    strip: Option<Rect>,
    /// The strip now, slid by the startup animation.
    shown: Option<Rect>,
    /// The picture's tint: how far the startup has faded the bar in.
    tint: Color32,
}

impl Default for GpuiBar {
    fn default() -> Self {
        Self {
            strip: None,
            shown: None,
            tint: Color32::WHITE,
        }
    }
}

impl ShellUi {
    /// Says where the bar is when GPUI draws it (`None` when it does not),
    /// which the startup animation and the tour point at.
    pub fn set_gpui_bar(&mut self, strip: Option<Rect>) {
        self.gpui_bar.strip = strip;
    }

    /// Where the bar's picture goes this frame, and its tint.
    #[must_use]
    pub fn gpui_bar_picture(&self) -> Option<(Rect, Color32)> {
        self.gpui_bar.shown.map(|rect| (rect, self.gpui_bar.tint))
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

    /// The part of the bar the shell keeps when GPUI draws the rest: the
    /// translucent fill and the frost behind it, which GPUI cannot draw,
    /// and the places the animation and the tour use. Returns whether GPUI
    /// draws the bar.
    pub(super) fn gpui_top_bar(&mut self, ui: &Ui, shell: &Shell, frame: &StartupFrame) -> bool {
        let Some(strip) = self.gpui_bar.strip else {
            self.gpui_bar.shown = None;
            return false;
        };
        let bar = strip.translate(vec2(0.0, frame.bar_offset));
        let opacity = self.look.top_bar * frame.shell_opacity.max(0.0);
        self.frost(bar, 0, opacity);
        // The colour GPUI paints its backdrop in, which it makes see-through.
        let fill = match shell.focused() {
            Some(_) => self.theme.surface,
            None => self.theme.background,
        };
        ui.painter()
            .rect_filled(bar, 0, fill.gamma_multiply(opacity));
        self.gpui_bar.shown = Some(bar);
        let fade = frame.shell_opacity.clamp(0.0, 1.0);
        self.gpui_bar.tint = Color32::from_white_alpha((fade * 255.0).round() as u8);
        self.bar_rect = Some(bar);
        let middle = bar.center().y;
        let button = |left: f32| {
            Rect::from_center_size(pos2(bar.left() + left + 8.0, middle), vec2(16.0, 16.0))
        };
        self.overview_rect = Some(button(10.0));
        self.controls_rect = None;
        self.search_rect = shell.effects.top_bar.search.then(|| button(38.0));
        true
    }
}
