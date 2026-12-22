//! What the shell paints itself, around the windows GPUI draws.
//!
//! The compositor renders three passes per output:
//!
//! 1. [`ShellUi::paint_decorations`] below client surfaces (shadows and
//!    borders).
//! 2. Client surfaces, at [`crate::shell::WindowPlacement::client`].
//! 3. [`ShellUi::show`] above them: the focus ring, the snap preview and what
//!    is under the top bar; and [`ShellUi::show_last`] above all of the chrome:
//!    the startup animation, the dimmed screen and the screen shutting.
//!
//! The canvas counts in logical compositor pixels.

use mcsapi::{Geometry, WindowId};
use mcsapi_canvas::{
    Canvas, Color32, Mesh, Order, Painter, Pos2, Rect, Shadow, Stroke, StrokeKind, Theme, Vec2,
};
use mcsapi_theme::Tokens;

use crate::{
    animation::{DOT, MotionClock, StartupAnimation, StartupFrame, arc, ease, f},
    effects::{BlurArea, Look},
    icons, motion,
    prompt::Prompt,
    shell::{DropTarget, Shell, WindowPlacement},
    tutorial::Target,
};

/// Converts a logical geometry to a rectangle.
pub fn to_rect(g: Geometry) -> Rect {
    Rect::from_min_size(
        Pos2::new(g.loc.x as f32, g.loc.y as f32),
        Vec2::new(g.size.w as f32, g.size.h as f32),
    )
}

/// What of `whole` is around `hole`: above it, below it and beside it.
pub fn around(whole: Rect, hole: Rect) -> impl Iterator<Item = Rect> {
    let (min, max) = (whole.min, whole.max);
    let sides = [
        Rect::from_min_max(min, Pos2::new(max.x, hole.top())),
        Rect::from_min_max(Pos2::new(min.x, hole.bottom()), max),
        Rect::from_min_max(Pos2::new(min.x, hole.top()), hole.left_bottom()),
        Rect::from_min_max(hole.right_top(), Pos2::new(max.x, hole.bottom())),
    ];
    sides.into_iter().filter(Rect::is_positive)
}

/// Width of the accent ring around the focused window, in logical pixels.
pub const FOCUS_RING: f32 = 2.0;

/// Width of the label-coloured border around a virtual machine's window,
/// in logical pixels: wider than the focus ring, so it still reads as a
/// label with the ring drawn over it.
pub const MACHINE_BORDER: f32 = 3.0;

/// How thick the line the screen shuts into is.
const SHUT_LINE: f32 = 4.0;

/// Persistent UI state for the shell chrome.
pub struct ShellUi {
    /// Shared colors (from mcsapi).
    pub theme: Theme,
    /// The theme's component tokens, radius and destructive colour
    /// included, for the edges of the windows GPUI draws.
    pub tokens: Tokens,
    /// The startup animation.
    pub startup: StartupAnimation,
    /// The screen shutting into a line before the session ends: asked
    /// for, and since when (ms on [`motion::now`]'s clock).
    shutting: Option<Option<f64>>,
    /// Whether it has shut.
    shut: bool,
    /// How many times as fast as the film the chrome moves, set by the host
    /// from how used to the desktop the person is
    /// ([`derisk_settings::familiarity`]).
    pub motion_speed: f32,
    /// The command palette.
    pub palette: Prompt,
    reduced_motion: bool,
    /// The startup animation's time, the session's sped up by
    /// [`ShellUi::motion_speed`], and where it was last frame.
    startup_clock: MotionClock,
    startup_ms: u32,
    look: Look,
    blurs: Vec<BlurArea>,
    /// Where the top bar's search button was drawn last frame.
    search_rect: Option<Rect>,
    /// The rest of the top bar.
    bar: bar::Bar,
    /// Where its overview button was, for the tour to point at.
    overview_rect: Option<Rect>,
    /// The dot a finished request folded the palette into, on its way to
    /// the focused window: when the fold began (ms on [`motion::now`]'s
    /// clock), and where the dot is.
    relay: Option<(f64, Pos2)>,
    /// The window the focus ring is around and when its ring started
    /// tracing in; a newly focused window's ring traces itself in.
    ring: (Option<WindowId>, f64),
    /// Where the notification cards were drawn last frame, for the host to
    /// give them the pointer.
    notification_rects: Vec<Rect>,
    /// How dark the screen of an idle session is by now, 0 to 1.
    dim: f32,
}

impl ShellUi {
    /// Creates UI state; `reduced_motion` shortens the startup animation, as
    /// do the reduce motion setting and low power mode.
    pub fn new(shell: &Shell, reduced_motion: bool) -> Self {
        Self {
            theme: Theme::default(),
            tokens: mcsapi_theme::Theme::dark().tokens(),
            startup: StartupAnimation {
                reduced_motion,
                bar_height: shell.profile().top_bar as f32,
            },
            shutting: None,
            shut: false,
            motion_speed: 1.0,
            palette: Prompt::default(),
            reduced_motion,
            startup_clock: MotionClock::default(),
            startup_ms: 0,
            look: shell.look(),
            blurs: Vec::new(),
            search_rect: None,
            bar: bar::Bar::default(),
            overview_rect: None,
            relay: None,
            // What is focused already is ringed from the start.
            ring: (
                shell
                    .placements()
                    .into_iter()
                    .find(|p| p.focused)
                    .map(|p| p.window),
                f64::NEG_INFINITY,
            ),
            notification_rects: Vec::new(),
            dim: 0.0,
        }
    }

    /// Whether the shell animates: not when reduced motion was asked for,
    /// nor when the Look setting (or low power mode) turns animation off.
    pub fn animates(&self, shell: &Shell) -> bool {
        !self.reduced_motion && shell.look().animate
    }

    /// Areas to blur under the translucent panels shown by the last
    /// [`ShellUi::show`], bottom to top. Empty when blur is off.
    pub fn blur_regions(&self) -> &[BlurArea] {
        &self.blurs
    }

    /// The startup animation's frame `elapsed_ms` after start. Low power mode
    /// skips the animation; reduced motion turns it into a cross-fade.
    pub fn startup_frame(&self, elapsed_ms: u32) -> StartupFrame {
        if self.look.low_power {
            StartupFrame::DONE
        } else {
            self.startup.frame(elapsed_ms)
        }
    }

    /// Whether the startup animation had finished by the last
    /// [`ShellUi::show`].
    pub fn startup_done(&self) -> bool {
        self.startup_frame(self.startup_ms).done
    }

    /// Records a panel filled with the background at `opacity` so the
    /// compositor blurs behind it. Nothing shows through an opaque or
    /// invisible panel, so those aren't blurred.
    pub fn frost(&mut self, area: Rect, corner_radius: u8, opacity: f32) {
        let opacity = opacity * f32::from(self.theme.background.a()) / 255.0;
        if self.look.blur == 0 || opacity <= 0.0 || opacity >= 1.0 {
            return;
        }
        let area = Geometry::new(
            (area.min.x.round() as i32, area.min.y.round() as i32).into(),
            (area.width().round() as i32, area.height().round() as i32).into(),
        );
        self.blurs.push(BlurArea {
            area,
            corner_radius,
            strength: self.look.blur,
        });
    }

    /// Paints each window's shadow and border, bottom to top.
    pub fn paint_decorations(&self, painter: &Painter, shell: &Shell) {
        for p in shell.placements() {
            self.paint_decoration(painter, shell, &p);
        }
    }

    /// Paints one window's shadow and border.
    ///
    /// Hosts that interleave decorations with client surfaces (so a window
    /// above covers the border of one below) call this per placement.
    ///
    /// There is no title bar: the client has the whole frame, and the top
    /// bar shows the focused window's title and buttons. So the border is
    /// drawn just outside the frame, where the surface cannot cover it.
    pub fn paint_decoration(&self, painter: &Painter, shell: &Shell, p: &WindowPlacement) {
        // A window that fills the work area needs no border, which would
        // only frame the screen.
        if p.frame == shell.work_area() {
            return;
        }
        let theme = &self.theme;
        let frame = to_rect(p.frame);
        // A soft shadow separates overlapping windows. Client surfaces are
        // drawn square, so the shadow is too.
        if shell.look().shadows {
            let shadow = Shadow {
                offset: Vec2::new(0.0, 6.0),
                blur: if p.focused { 28.0 } else { 16.0 },
                color: Color32::from_black_alpha(if p.focused { 150 } else { 90 }),
            };
            painter.rect(shadow.as_shape(frame, 0));
        }
        // A window from a virtual machine wears its machine's label all the
        // way round, as Qubes draws it, so where a window came from shows
        // even when it is not focused and the top bar names another.
        // Unfocused, the colour fades toward the background.
        let stroke = match shell.window_machine(p.window) {
            Some(machine) => {
                let colour = icons::machine_colour(machine.label);
                Stroke::new(
                    MACHINE_BORDER,
                    if p.focused {
                        colour
                    } else {
                        colour.lerp_to_gamma(theme.background, 0.45)
                    },
                )
            }
            None => Stroke::new(1.0, theme.border),
        };
        painter.rect_stroke(frame, 0, stroke, StrokeKind::Outside);
    }

    /// Rings the focused window in the accent, just outside its frame.
    ///
    /// The ring is chrome, drawn above every surface, under the bars and
    /// the palette, so a window above never hides which one has focus. A
    /// window filling the work area has no frame to ring.
    ///
    /// When focus moves to another window its ring traces itself in, as
    /// the film's does: clockwise from the top-left corner, 40 frames,
    /// expo-out.
    fn focus_ring(&mut self, canvas: &Canvas, shell: &Shell) {
        let Some(p) = ringed(shell) else {
            return;
        };
        if self.ring.0 != Some(p.window) {
            self.ring = (Some(p.window), motion::now(canvas));
        }
        let traced = motion::since(canvas, self.ring.1, f(40), ease::OUT);
        if traced <= 0.0 {
            return;
        }
        let painter = canvas.painter(Order::Background);
        // A machine's window is ringed in its label, not the accent: the
        // ring is the part of the frame left showing around the surface.
        let colour = shell
            .window_machine(p.window)
            .map_or(self.theme.accent, |m| icons::machine_colour(m.label));
        let stroke = Stroke::new(FOCUS_RING, colour);
        if traced < 1.0 {
            // The stroke's middle line, so it lands where the finished
            // ring is drawn.
            let half = FOCUS_RING / 2.0;
            let line = motion::outline(to_rect(p.frame).expand(half), 0.0, traced);
            painter.line(line, stroke);
            return;
        }
        // Square, like the surface it rings.
        painter.rect_stroke(to_rect(p.frame), 0, stroke, StrokeKind::Outside);
    }

    /// Has the focused window's ring wait for the dot the palette folds
    /// into, until [`ShellUi::relay_from`] sends it off.
    pub fn hold_ring(&mut self, shell: &Shell) {
        if let Some(p) = ringed(shell) {
            self.ring = (Some(p.window), f64::INFINITY);
        }
    }

    /// Sends the dot from `at` to the focused window; the palette began to
    /// fold into it at `since`, on [`motion::now`]'s clock.
    pub fn relay_from(&mut self, since: f64, at: Pos2) {
        self.relay = Some((since, at));
    }

    /// Where the top bar's search button was drawn last frame.
    #[must_use]
    pub fn search_rect(&self) -> Option<Rect> {
        self.search_rect
    }

    /// What a step of the tour points at.
    #[must_use]
    pub fn tour_target(&self, target: Target) -> Option<Rect> {
        match target {
            Target::Nothing => return None,
            Target::TopBar | Target::WindowControls => None,
            Target::Search => self.search_rect,
            Target::Overview => self.overview_rect,
        }
        .or(self.bar.rect)
    }

    /// The dot a finished request folded the palette into carries the
    /// result to the focused window, as the film's does: it waits where the
    /// palette was, flies along an arc to the window's top-left corner
    /// (24 to 90 frames after the fold began, settling at rest), and the
    /// window's ring traces in from there (see [`ShellUi::focus_ring`]).
    fn relay(&mut self, canvas: &Canvas, shell: &Shell) {
        let Some((at, from)) = self.relay else {
            return;
        };
        let Some(p) = ringed(shell) else {
            self.relay = None;
            return;
        };
        let arrives = at + f64::from(f(90));
        // The ring waits for the dot.
        self.ring = (Some(p.window), arrives);
        let flown = motion::since(canvas, at + f64::from(f(24)), f(66), ease::REST);
        if !motion::enabled(canvas) || motion::now(canvas) >= arrives {
            self.relay = None;
            return;
        }
        let corner = to_rect(p.frame).min + Vec2::new(2.0, 2.0);
        let (x, y) = arc((from.x, from.y), (corner.x, corner.y), flown, 0.16);
        canvas.painter(Order::Foreground).circle_filled(
            Pos2::new(x, y),
            DOT / 2.0,
            self.theme.accent,
        );
    }

    /// Starts a frame: takes the look and the theme in, and forgets the last
    /// frame's blurs. Before anything of the chrome is painted.
    pub fn begin(&mut self, canvas: &Canvas, shell: &Shell) {
        self.look = shell.look();
        self.blurs.clear();
        self.startup.reduced_motion = self.reduced_motion || !self.look.animate;
        motion::set_enabled(canvas, !self.startup.reduced_motion);
        motion::set_speed(canvas, self.motion_speed);
    }

    /// Shows what is under the rest of the chrome, above client surfaces.
    ///
    /// `elapsed_ms` is time since the session started (drives the startup
    /// animation).
    pub fn show(&mut self, canvas: &Canvas, shell: &Shell, elapsed_ms: u32) {
        self.startup_clock.set_speed(self.motion_speed);
        self.startup_ms = self.startup_clock.at(f64::from(elapsed_ms)) as u32;
        let frame = self.startup_frame(self.startup_ms);
        self.palette.follow(shell);
        self.relay(canvas, shell);
        if !shell.overview_visible() {
            self.focus_ring(canvas, shell);
        }
        self.drag_preview(canvas, shell);
        self.top_bar(canvas, shell, &frame);
    }

    /// Shows what is over the rest of the chrome: the startup animation, the
    /// dimmed screen of a session nobody uses, and the screen shutting.
    pub fn show_last(&mut self, canvas: &Canvas, shell: &Shell) {
        let frame = self.startup_frame(self.startup_ms);
        if !frame.done {
            let painter = canvas.painter(Order::Foreground);
            paint_startup(
                &painter,
                to_rect(shell.output()),
                frame,
                &self.theme,
                self.search_rect,
            );
            canvas.request_repaint();
        }
        self.dim(canvas, shell);
        self.shutter(canvas, shell);
    }

    /// Fades the screen when nobody used the session for a while, over a
    /// second and over the chrome as well, until the next key or pointer
    /// movement.
    fn dim(&mut self, canvas: &Canvas, shell: &Shell) {
        let target = if shell.dimmed { 1.0 } else { 0.0 };
        if self.dim != target {
            let step = canvas.frame().step;
            self.dim += (target - self.dim).clamp(-step, step);
            canvas.request_repaint();
        }
        if self.dim > 0.0 {
            let black = Color32::from_black_alpha((self.dim * 170.0) as u8);
            let screen = to_rect(shell.output());
            canvas.painter(Order::Top).rect_filled(screen, 0, black);
        }
    }

    /// Shuts the screen into the boot screen's line, as the film's phone
    /// does, before the session ends: the host holds a power off, reboot or
    /// log out until [`ShellUi::has_shut`].
    pub fn shut_down(&mut self) {
        self.shutting.get_or_insert(None);
    }

    /// Whether the screen has shut since [`ShellUi::shut_down`].
    pub fn has_shut(&self) -> bool {
        self.shut
    }

    /// Opens the screen again, when the session did not end after all.
    pub fn open_up(&mut self) {
        self.shutting = None;
        self.shut = false;
    }

    /// The screen presses into a 4 pixel bar from top and bottom (16
    /// frames, expo-in) as what it showed fades (the first 13), turning to
    /// the accent once it is nearly a bar; from the 10th frame the bar
    /// narrows to 300 pixels (16 frames).
    fn shutter(&mut self, canvas: &Canvas, shell: &Shell) {
        let Some(started) = self.shutting else {
            return;
        };
        let at = started.unwrap_or_else(|| motion::now(canvas));
        self.shutting = Some(Some(at));
        let pressed = motion::since(canvas, at, f(16), ease::IN);
        let faded = motion::since(canvas, at, f(16) * 0.8, ease::SMOOTH);
        let narrowed = motion::since(canvas, at + f64::from(f(10)), f(16), ease::SMOOTH);
        self.shut = narrowed >= 1.0;
        let screen = to_rect(shell.output());
        let bar = Rect::from_center_size(
            screen.center(),
            Vec2::new(
                screen.width() + (300.0 - screen.width()) * narrowed,
                screen.height() + (SHUT_LINE - screen.height()) * pressed,
            ),
        );
        let painter = canvas.painter(Order::Top);
        let ground = self.theme.background;
        for side in around(screen, bar) {
            painter.rect_filled(side, 0, ground);
        }
        let teal = ((pressed - 0.7) / 0.3).clamp(0.0, 1.0);
        let fill = self.theme.surface.lerp_to_gamma(self.theme.accent, teal);
        painter.rect_filled(bar, SHUT_LINE / 2.0 * pressed, fill.gamma_multiply(faded));
    }

    fn drag_preview(&self, canvas: &Canvas, shell: &Shell) {
        let preview = match shell.drag_target() {
            Some(DropTarget::Snap { preview, .. } | DropTarget::Tile { preview, .. }) => preview,
            _ => return,
        };
        let r = to_rect(preview);
        let painter = canvas.painter(Order::Background);
        painter.rect_filled(r, 12, self.theme.accent.gamma_multiply(0.18));
        painter.rect_stroke(
            r,
            12,
            Stroke::new(2.0, self.theme.accent),
            StrokeKind::Inside,
        );
    }

    /// Notes where the notification cards are.
    pub fn set_notification_rects(&mut self, rects: Vec<Rect>) {
        self.notification_rects = rects;
    }

    /// Where the notification cards are. Hosts give them the pointer, so a
    /// click on a card never reaches the window under it.
    pub fn notification_rects(&self) -> &[Rect] {
        &self.notification_rects
    }
}

/// What the person did to a notification card this frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotificationInput {
    /// Pressed a button, or clicked the card for its `default` action: the
    /// notification and the action's key.
    Action(u32, String),
    /// Pressed the card's ×.
    Dismiss(u32),
    /// The pointer rests on the card.
    Hover(u32),
}

/// The focused window, when it has a frame to ring: not filling the
/// work area.
fn ringed(shell: &Shell) -> Option<WindowPlacement> {
    shell
        .placements()
        .into_iter()
        .find(|p| p.focused)
        .filter(|p| p.frame != shell.work_area())
}

/// Paints the desktop wallpaper: a vertical gradient with a soft accent glow
/// and the derisk mark in the lower right corner.
pub fn paint_wallpaper(painter: &Painter, screen: Rect, theme: &Theme) {
    let top = Color32::from_rgb(17, 24, 39);
    let bottom = Color32::from_rgb(30, 27, 75);
    let mut mesh = Mesh::default();
    mesh.colored_vertex(screen.min, top);
    mesh.colored_vertex(screen.right_top(), top);
    mesh.colored_vertex(screen.left_bottom(), bottom);
    mesh.colored_vertex(screen.max, bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    painter.mesh(mesh);
    painter.mesh(glow_mesh(screen, theme.accent));
    let mark = screen.max - Vec2::new(64.0, 56.0);
    painter.circle_filled(mark, 18.0, theme.accent.gamma_multiply(0.35));
    // The mark's d: its bowl, and its stem on the right.
    let ink = Stroke::new(1.5, theme.background.gamma_multiply(0.9));
    painter.circle_stroke(mark + Vec2::new(-0.5, 3.0), 4.0, ink);
    let stem = mark + Vec2::new(4.5, 0.0);
    let half = Vec2::new(0.0, 8.0);
    painter.line(vec![stem - half, stem + half], ink);
}

/// The wallpaper's glow: twelve faint accent circles, each smaller than the
/// last, around a point right of and below the centre. Painted as twelve
/// circles it covered the screen almost three times over every frame, more
/// than everything else on an idle desktop together, so it is one mesh of
/// rings instead, each ring the colour those circles stacked to there, and
/// every pixel is drawn once.
fn glow_mesh(screen: Rect, accent: Color32) -> Mesh {
    const CIRCLES: usize = 12;
    const SEGMENTS: usize = 128;
    let glow = screen.center() + Vec2::new(screen.width() * 0.22, screen.height() * 0.18);
    let radius = |i: usize| screen.height() * (0.55 - i as f32 * 0.04);
    let layer = accent.gamma_multiply(0.012);
    let alpha = f32::from(layer.a()) / 255.0;
    // `layers` of the premultiplied colour blended over each other are the
    // colour times 1 + (1 - a) + (1 - a)² + ... for that many terms.
    let stacked = |layers: usize| {
        let gain = if alpha > 0.0 {
            (1.0 - (1.0 - alpha).powi(layers as i32)) / alpha
        } else {
            layers as f32
        };
        let [r, g, b, a] = layer
            .to_array()
            .map(|c| (f32::from(c) * gain).round() as u8);
        Color32::from_rgba_premultiplied(r, g, b, a)
    };
    let point = |r: f32, k: usize| {
        let t = k as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        glow + Vec2::new(t.cos(), t.sin()) * r
    };
    let mut mesh = Mesh::default();
    for i in 0..CIRCLES {
        let color = stacked(i + 1);
        let outer = radius(i);
        // The innermost circle is a disc; the rest are rings out to the
        // next circle in.
        let inner = (i + 1 < CIRCLES).then(|| radius(i + 1));
        let base = mesh.vertices.len() as u32;
        if let Some(inner) = inner {
            for k in 0..SEGMENTS {
                mesh.colored_vertex(point(outer, k), color);
                mesh.colored_vertex(point(inner, k), color);
            }
            for k in 0..SEGMENTS as u32 {
                let next = (k + 1) % SEGMENTS as u32;
                let (o, n) = (base + 2 * k, base + 2 * next);
                mesh.add_triangle(o, o + 1, n);
                mesh.add_triangle(o + 1, n + 1, n);
            }
        } else {
            mesh.colored_vertex(glow, color);
            for k in 0..SEGMENTS {
                mesh.colored_vertex(point(outer, k), color);
            }
            for k in 0..SEGMENTS as u32 {
                let next = (k + 1) % SEGMENTS as u32;
                mesh.add_triangle(base, base + 1 + k, base + 1 + next);
            }
        }
    }
    mesh
}

/// Paints one frame of the startup animation over `screen`: the cover with
/// the iris the desktop shows through, the ring, and the dot on its way to
/// `field` (the search button's frame, when the top bar has one).
pub fn paint_startup(
    painter: &Painter,
    screen: Rect,
    frame: StartupFrame,
    theme: &Theme,
    field: Option<Rect>,
) {
    use crate::animation::{DOT, RING_RADIUS, RING_WIDTH, arc};
    let center = screen.center();
    let corner = screen.size().length() / 2.0;
    let iris = frame.reveal.radius(corner);
    if iris <= 0.0 {
        painter.rect_filled(screen, 0, theme.background);
    } else if iris.is_finite() {
        // Everything outside the iris: a ring out past the corners.
        let outer = corner + 2.0;
        if iris < outer {
            painter.circle_stroke(
                center,
                (iris + outer) / 2.0,
                Stroke::new(outer - iris, theme.background),
            );
        }
    }
    if frame.cover > 0.0 {
        painter.rect_filled(screen, 0, theme.background.gamma_multiply(frame.cover));
    }
    if frame.sweep > 0.0 {
        // Clockwise from twelve o'clock.
        let steps = 96;
        let sweep = frame.sweep * std::f32::consts::TAU;
        let points: Vec<Pos2> = (0..=steps)
            .map(|i| {
                let a = -std::f32::consts::FRAC_PI_2 + sweep * i as f32 / steps as f32;
                center + Vec2::new(a.cos(), a.sin()) * RING_RADIUS
            })
            .collect();
        painter.line(points, Stroke::new(RING_WIDTH, theme.accent));
    }
    if frame.bloom > 0.0 {
        painter.circle_stroke(
            center,
            iris,
            Stroke::new(
                RING_WIDTH + 6.0 * frame.bloom,
                theme.accent.gamma_multiply(1.0 - 0.6 * frame.bloom),
            ),
        );
    }
    if frame.open < 1.0 {
        let target = field.map_or(center, |f| f.center());
        let (x, y) = arc(
            (center.x, center.y),
            (target.x, target.y),
            frame.flight,
            -0.18,
        );
        // Landed, it opens into the field's focus outline as it fades.
        let to = field.map_or(Vec2::new(DOT, DOT), |f| f.size() + Vec2::new(6.0, 6.0));
        let size = Vec2::new(DOT, DOT) + (to - Vec2::new(DOT, DOT)) * frame.open;
        painter.rect_filled(
            Rect::from_center_size(Pos2::new(x, y), size * frame.dot_scale),
            DOT,
            theme.accent.gamma_multiply(1.0 - frame.open),
        );
    }
}

mod bar;
