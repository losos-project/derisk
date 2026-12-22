//! egui rendering of the shell surfaces.
//!
//! The compositor renders three passes per output:
//!
//! 1. [`ShellUi::paint_decorations`] below client surfaces (shadows and
//!    borders).
//! 2. Client surfaces, at [`crate::shell::WindowPlacement::client`].
//! 3. [`ShellUi::show`] above them: top bar with global menu and tray, snap
//!    preview and Snap Assist, the overview with widgets, the command
//!    palette, and the startup animation.
//!
//! Logical compositor pixels map 1:1 to egui points; set
//! `pixels_per_point` to the output scale.

use std::{cell::RefCell, collections::HashMap, sync::Arc};

use derisk_settings::{BarPosition, Shortcut, Shortcuts};
use egui::{
    Align, Align2, Color32, FontId, Id, Layout, Order, Painter, Pos2, Rect, RichText, Sense,
    Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, UiBuilder, accesskit::Role, pos2, vec2,
};
use mcsapi::{Geometry, WindowId};
use mcsapi_components::Tokens;
use mcsapi_ui::{Theme, egui};

use crate::{
    action::Action,
    animation::{DOT, MotionClock, StartupAnimation, StartupFrame, arc, ease, f},
    apps::AppLook,
    conversation::Source,
    decorations::Button,
    effects::{BlurArea, Look},
    icons,
    menu::{Menu, MenuEntry},
    motion,
    overview::Battery,
    prompt::Prompt,
    shell::{DropTarget, Shell, WindowPlacement},
    tutorial::Target,
};

/// Converts a logical geometry to an egui rectangle.
pub fn to_rect(g: Geometry) -> Rect {
    Rect::from_min_size(
        pos2(g.loc.x as f32, g.loc.y as f32),
        vec2(g.size.w as f32, g.size.h as f32),
    )
}

/// Gives a widget its role and name for screen readers and agents. egui
/// names widgets after their text, which for the chrome is often a symbol
/// (◆, ✨, ⚠) or nothing at all for areas drawn with the painter.
fn name(ui: &Ui, response: &egui::Response, role: Role, label: impl Into<String>) {
    let label = label.into();
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(role);
        node.set_label(label);
    });
}

/// Decoded app icons by icon theme generation and icon name, `None` for
/// names no theme has.
type AppIcons = RefCell<HashMap<(u64, String), Option<Arc<egui::ColorImage>>>>;

/// The battery as its symbolic icon and percentage.
fn battery(ui: &mut Ui, b: Battery, color: Color32) -> egui::Response {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let icon = icons::battery(b.percent, b.charging);
        let text = RichText::new(format!("{}%", b.percent)).color(color);
        // In the top bar's right-to-left half the first widget lands
        // rightmost, so the icon goes second there to read "▮ 80%".
        if ui.layout().prefer_right_to_left() {
            ui.label(text);
            icons::show(ui, &icon, 16.0, color);
        } else {
            icons::show(ui, &icon, 16.0, color);
            ui.label(text);
        }
    })
    .response
}

/// Paints an app's icon into `r`: the icon theme's, else the app's
/// glyph, else its initial on an accent tile, so every window has one.
fn paint_app_icon(app_icons: &AppIcons, theme: &Theme, painter: &Painter, r: Rect, look: &AppLook) {
    // Keyed by the icon theme too, so changing it shows its icons.
    let generation = icons::generation();
    let image = app_icons
        .borrow_mut()
        .entry((generation, look.icon.to_owned()))
        .or_insert_with(|| icons::load(&icons::find(look.icon, ICON_PX)?, ICON_PX).map(Arc::new))
        .clone();
    // Title bars and the chrome are separate egui contexts with their own
    // textures, so each context uploads the icon once and keeps it.
    let texture = image.map(|image| {
        let ctx = painter.ctx();
        let id = Id::new(("derisk-app-icon", generation, look.icon));
        ctx.data(|d| d.get_temp::<TextureHandle>(id))
            .unwrap_or_else(|| {
                let texture = ctx.load_texture(
                    format!("derisk-app-icon:{}", look.icon),
                    image,
                    TextureOptions::LINEAR,
                );
                ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
                texture
            })
    });
    if let Some(texture) = texture {
        let [w, h] = texture.size().map(|n| n.max(1) as f32);
        let scale = r.width().min(r.height()) / w.max(h);
        painter.image(
            texture.id(),
            Rect::from_center_size(r.center(), vec2(w, h) * scale),
            Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    } else if !look.glyph.is_empty() {
        painter.text(
            r.center(),
            Align2::CENTER_CENTER,
            look.glyph,
            FontId::proportional(r.height() * 0.8),
            theme.foreground,
        );
    } else {
        painter.rect_filled(r, r.height() * 0.25, theme.accent);
        let initial: String = look
            .name
            .chars()
            .take(1)
            .flat_map(char::to_uppercase)
            .collect();
        painter.text(
            r.center(),
            Align2::CENTER_CENTER,
            initial,
            FontId::proportional(r.height() * 0.6),
            theme.background,
        );
    }
}

/// Black or white, whichever reads on `fill`: a label's colour is fixed,
/// so the text on it cannot follow the theme.
/// `text` on a pill filled with `fill`, in whichever of black and white
/// reads on it: a machine's name in its label's colour.
fn pill(ui: &mut Ui, text: &str, fill: Color32) -> egui::Response {
    let font = egui::FontId::proportional(13.0);
    let ink = on(fill);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, ink);
    let pad = vec2(8.0, 2.0);
    let (rect, response) = ui.allocate_exact_size(galley.size() + 2.0 * pad, Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().rect_filled(rect, rect.height() / 2.0, fill);
        ui.painter().galley(rect.min + pad, galley, ink);
    }
    response
}

fn on(fill: Color32) -> Color32 {
    let [r, g, b, _] = fill.to_array();
    // Rec. 709 luma, near enough for picking between two colours.
    let luma = 0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b);
    if luma > 140.0 {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

fn elide(text: &str, width: f32, size: f32) -> String {
    let max = ((width / (size * 0.55)) as usize).max(1);
    if text.chars().count() <= max {
        text.to_owned()
    } else {
        let mut s: String = text.chars().take(max.saturating_sub(1)).collect();
        s.push('…');
        s
    }
}

/// A step of dragging the focused window's title in the top bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TitleDrag {
    /// Which step.
    pub phase: TitleDragPhase,
    /// Where the pointer was.
    pub at: Pos2,
}

/// Where a drag of the top bar's title is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TitleDragPhase {
    /// The pointer moved far enough to start dragging.
    Start,
    /// It moved on.
    Move,
    /// It was let go.
    End,
}

/// Width of the accent ring around the focused window, in logical pixels.
pub const FOCUS_RING: f32 = 2.0;

/// Width of the label-coloured border around a virtual machine's window,
/// in logical pixels: wider than the focus ring, so it still reads as a
/// label with the ring drawn over it.
pub const MACHINE_BORDER: f32 = 3.0;

/// How thick the line the screen shuts into is.
const SHUT_LINE: f32 = 4.0;

fn card<R>(ui: &mut Ui, theme: &Theme, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(1.0, theme.border))
        .corner_radius(12)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// Persistent UI state for the shell chrome.
pub struct ShellUi {
    /// Shared colors (from mcsapi).
    pub theme: Theme,
    /// The theme's component tokens, radius and destructive colour
    /// included, for what the chrome draws with mcsapi's components.
    pub tokens: Tokens,
    /// The startup animation.
    pub startup: StartupAnimation,
    /// The screen shutting into a line before the session ends: asked
    /// for, and since when (ms on [`motion::now`]'s clock).
    shutting: Option<Option<f64>>,
    /// Whether it has shut.
    shut: bool,
    /// The shortcuts as bound, for the list Super+/ shows; set by the host.
    pub shortcuts: Shortcuts,
    /// How many times as fast as the film the chrome moves, set by the host
    /// from how used to the desktop the person is
    /// ([`derisk_settings::familiarity`]).
    pub motion_speed: f32,
    tray: Option<(u64, Vec<TextureHandle>)>,
    /// The command palette.
    pub palette: Prompt,
    reply: Option<String>,
    reduced_motion: bool,
    /// The startup animation's time, the session's sped up by
    /// [`ShellUi::motion_speed`], and where it was last frame.
    startup_clock: MotionClock,
    startup_ms: u32,
    look: Look,
    blurs: Vec<BlurArea>,
    /// How far an auto-hidden top bar is revealed, 0 (hidden) to 1.
    bar_shown: f32,
    /// Where the top bar took the pointer in the last frame; `None` while it
    /// is hidden.
    bar_rect: Option<Rect>,
    /// What the focused window's title in the top bar was dragged through
    /// since the host last asked.
    title_drags: Vec<TitleDrag>,
    /// Where the top bar's search button was drawn last frame.
    search_rect: Option<Rect>,
    /// The top bar when GPUI draws it.
    gpui_bar: gpui_bar::GpuiBar,
    /// Where the top bar's overview button and the focused window's
    /// buttons and title were drawn last frame, for the tour to point at.
    overview_rect: Option<Rect>,
    controls_rect: Option<Rect>,
    /// The tour's card on screen, and whether the tour showed last frame
    /// (opening it again starts from the first card).
    /// Move keyboard focus into the top bar next frame (Super+B).
    focus_bar: bool,
    /// Decoded app icons by theme name or path, `None` when the theme has
    /// none. Behind a `RefCell` because title bars paint through `&self`.
    icons: AppIcons,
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
    /// "Show anyway" was pressed on the cover, for the host to take.
    show_anyway: bool,
}

/// Pixels app icons are decoded at: crisp up to 32 points at 2x, the largest
/// the shell draws them on a HiDPI screen.
const ICON_PX: u32 = 64;

impl ShellUi {
    /// Creates UI state; `reduced_motion` shortens the startup animation, as
    /// do the reduce motion setting and low power mode.
    pub fn new(shell: &Shell, reduced_motion: bool) -> Self {
        Self {
            theme: Theme::default(),
            tokens: Tokens::default(),
            startup: StartupAnimation {
                reduced_motion,
                bar_height: shell.profile().top_bar as f32,
            },
            shutting: None,
            shut: false,
            shortcuts: Shortcuts::default(),
            motion_speed: 1.0,
            tray: None,
            palette: Prompt::default(),
            reply: None,
            reduced_motion,
            startup_clock: MotionClock::default(),
            startup_ms: 0,
            look: shell.look(),
            blurs: Vec::new(),
            bar_shown: 1.0,
            bar_rect: None,
            title_drags: Vec::new(),
            focus_bar: false,
            search_rect: None,
            gpui_bar: gpui_bar::GpuiBar::default(),
            overview_rect: None,
            controls_rect: None,
            icons: RefCell::default(),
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
            show_anyway: false,
        }
    }

    /// Whether the shell animates: not when reduced motion was asked for,
    /// nor when the Look setting (or low power mode) turns animation off.
    pub fn animates(&self, shell: &Shell) -> bool {
        !self.reduced_motion && shell.look().animate
    }

    /// Paints an app's icon into `r`; see [`paint_app_icon`].
    fn paint_app_icon(&self, painter: &Painter, r: Rect, look: &AppLook) {
        paint_app_icon(&self.icons, &self.theme, painter, r, look);
    }

    /// Where the top bar was drawn by the last [`ShellUi::show`]; `None`
    /// while auto-hide keeps it off screen. Hosts give it the pointer there.
    pub fn bar_rect(&self) -> Option<Rect> {
        self.bar_rect
    }

    /// The drags of the focused window's title in the top bar since the
    /// last call, for the host to move the window with (see
    /// [`Shell::grab_title`]).
    pub fn take_title_drags(&mut self) -> Vec<TitleDrag> {
        std::mem::take(&mut self.title_drags)
    }

    /// Moves keyboard focus to the top bar's first button on the next
    /// frame, so it can be used without a pointer: Tab and Shift+Tab walk
    /// it, Enter or Space press, Escape returns to the window.
    pub fn focus_top_bar(&mut self) {
        self.focus_bar = true;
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

    /// The assistant's last reply, if any.
    pub fn assistant_reply(&self) -> Option<&str> {
        self.reply.as_deref()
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
            painter.add(
                egui::epaint::Shadow {
                    offset: [0, 6],
                    blur: if p.focused { 28 } else { 16 },
                    spread: 0,
                    color: Color32::from_black_alpha(if p.focused { 150 } else { 90 }),
                }
                .as_shape(frame, 0),
            );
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
    fn focus_ring(&mut self, ui: &Ui, shell: &Shell) {
        let Some(p) = ringed(shell) else {
            return;
        };
        let ctx = ui.ctx();
        if self.ring.0 != Some(p.window) {
            self.ring = (Some(p.window), motion::now(ctx));
        }
        let traced = motion::since(ctx, self.ring.1, f(40), ease::OUT);
        if traced <= 0.0 {
            return;
        }
        let painter = ctx.layer_painter(egui::LayerId::new(
            Order::Background,
            Id::new("derisk-focus-ring"),
        ));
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
            painter.add(egui::Shape::line(line, stroke));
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
            Target::TopBar => None,
            Target::WindowControls => self.controls_rect,
            Target::Search => self.search_rect,
            Target::Overview => self.overview_rect,
        }
        .or(self.bar_rect)
    }

    /// The dot a finished request folded the palette into carries the
    /// result to the focused window, as the film's does: it waits where the
    /// palette was, flies along an arc to the window's top-left corner
    /// (24 to 90 frames after the fold began, settling at rest), and the
    /// window's ring traces in from there (see [`ShellUi::focus_ring`]).
    fn relay(&mut self, ui: &Ui, shell: &Shell) {
        let Some((at, from)) = self.relay else {
            return;
        };
        let Some(p) = ringed(shell) else {
            self.relay = None;
            return;
        };
        let ctx = ui.ctx();
        let arrives = at + f64::from(f(90));
        // The ring waits for the dot.
        self.ring = (Some(p.window), arrives);
        let flown = motion::since(ctx, at + f64::from(f(24)), f(66), ease::REST);
        if !motion::enabled(ctx) || motion::now(ctx) >= arrives {
            self.relay = None;
            return;
        }
        let corner = to_rect(p.frame).min + vec2(2.0, 2.0);
        let (x, y) = arc((from.x, from.y), (corner.x, corner.y), flown, 0.16);
        ctx.layer_painter(egui::LayerId::new(
            Order::Foreground,
            Id::new("derisk-relay"),
        ))
        .circle_filled(pos2(x, y), DOT / 2.0, self.theme.accent);
    }

    /// Starts a frame: takes the look and the theme in, and forgets the last
    /// frame's blurs. Before anything of the chrome is painted.
    pub fn begin(&mut self, ctx: &egui::Context, shell: &Shell) {
        self.look = shell.look();
        self.blurs.clear();
        // mcsapi's components, and the edges of the windows GPUI draws, read
        // their colours from the context.
        self.tokens.install(ctx);
        self.startup.reduced_motion = self.reduced_motion || !self.look.animate;
        motion::set_enabled(ctx, !self.startup.reduced_motion);
        motion::set_speed(ctx, self.motion_speed);
    }

    /// Shows the chrome above client surfaces and returns requested actions.
    ///
    /// `elapsed_ms` is time since the session started (drives the startup
    /// animation). Pass the root `Ui` from `Context::run_ui`.
    pub fn show(&mut self, ui: &mut Ui, shell: &Shell, elapsed_ms: u32) -> Vec<Action> {
        let mut actions = Vec::new();
        self.startup_clock.set_speed(self.motion_speed);
        self.startup_ms = self.startup_clock.at(f64::from(elapsed_ms)) as u32;
        let frame = self.startup_frame(self.startup_ms);
        self.palette.follow(shell);
        self.relay(ui, shell);
        if !shell.overview_visible() {
            self.focus_ring(ui, shell);
        }
        self.drag_preview(ui, shell);
        self.top_bar(ui, shell, frame, &mut actions);
        if !frame.done {
            let painter = ui.ctx().layer_painter(egui::LayerId::new(
                Order::Foreground,
                Id::new("derisk-startup"),
            ));
            paint_startup(
                &painter,
                to_rect(shell.output()),
                frame,
                &self.theme,
                self.search_rect,
            );
            ui.ctx().request_repaint();
        }
        // Nobody used the session for a while: fade the screen, over the
        // chrome as well, until the next key or pointer movement.
        let dim = ui
            .ctx()
            .animate_bool_with_time(Id::new("derisk-idle-dim"), shell.dimmed, 1.0);
        if dim > 0.0 {
            ui.ctx()
                .layer_painter(egui::LayerId::new(Order::Debug, Id::new("derisk-idle-dim")))
                .rect_filled(
                    to_rect(shell.output()),
                    0,
                    Color32::from_black_alpha((dim * 170.0) as u8),
                );
        }
        self.shutter(ui, shell);
        actions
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
    fn shutter(&mut self, ui: &Ui, shell: &Shell) {
        let Some(started) = self.shutting else {
            return;
        };
        let ctx = ui.ctx();
        let at = started.unwrap_or_else(|| motion::now(ctx));
        self.shutting = Some(Some(at));
        let pressed = motion::since(ctx, at, f(16), ease::IN);
        let faded = motion::since(ctx, at, f(16) * 0.8, ease::SMOOTH);
        let narrowed = motion::since(ctx, at + f64::from(f(10)), f(16), ease::SMOOTH);
        self.shut = narrowed >= 1.0;
        let screen = to_rect(shell.output());
        let bar = Rect::from_center_size(
            screen.center(),
            vec2(
                screen.width() + (300.0 - screen.width()) * narrowed,
                screen.height() + (SHUT_LINE - screen.height()) * pressed,
            ),
        );
        let painter =
            ctx.layer_painter(egui::LayerId::new(Order::Debug, Id::new("derisk-shutter")));
        let ground = self.theme.background;
        for side in [
            Rect::from_min_max(screen.min, pos2(screen.max.x, bar.top())),
            Rect::from_min_max(pos2(screen.min.x, bar.bottom()), screen.max),
            Rect::from_min_max(
                pos2(screen.min.x, bar.top()),
                pos2(bar.left(), bar.bottom()),
            ),
            Rect::from_min_max(
                pos2(bar.right(), bar.top()),
                pos2(screen.max.x, bar.bottom()),
            ),
        ] {
            if side.is_positive() {
                painter.rect_filled(side, 0, ground);
            }
        }
        let teal = ((pressed - 0.7) / 0.3).clamp(0.0, 1.0);
        let fill = self.theme.surface.lerp_to_gamma(self.theme.accent, teal);
        painter.rect_filled(bar, SHUT_LINE / 2.0 * pressed, fill.gamma_multiply(faded));
    }

    fn drag_preview(&self, ui: &Ui, shell: &Shell) {
        let preview = match shell.drag_target() {
            Some(DropTarget::Snap { preview, .. } | DropTarget::Tile { preview, .. }) => preview,
            _ => return,
        };
        let r = to_rect(preview);
        let painter = ui.painter();
        painter.rect_filled(r, 12, self.theme.accent.gamma_multiply(0.18));
        painter.rect_stroke(
            r,
            12,
            Stroke::new(2.0, self.theme.accent),
            StrokeKind::Inside,
        );
    }

    fn top_bar(
        &mut self,
        ui: &mut Ui,
        shell: &Shell,
        frame: StartupFrame,
        actions: &mut Vec<Action>,
    ) {
        let prefs = shell.effects.top_bar;
        // GPUI draws the bar: the shell keeps only what goes under it.
        if shell.external_bar {
            if !self.gpui_top_bar(ui, shell, &frame) {
                self.bar_rect = None;
                self.overview_rect = None;
                self.controls_rect = None;
                self.search_rect = None;
            }
            return;
        }
        let home = to_rect(shell.bar_area());
        let height = home.height();
        let bottom = prefs.position == BarPosition::Bottom;
        // Auto-hide: reveal while the pointer touches the bar's edge or is
        // over the bar, and while the overview, palette or startup show.
        let target = if prefs.autohide && frame.done {
            let output = to_rect(shell.output());
            let pointer = ui.ctx().input(|i| i.pointer.latest_pos());
            let at_edge = pointer.is_some_and(|p| {
                if bottom {
                    p.y >= output.bottom() - 2.0
                } else {
                    p.y <= output.top() + 1.0
                }
            });
            let over = pointer.is_some_and(|p| self.bar_rect.is_some_and(|r| r.contains(p)));
            let open = shell.overview_visible() || shell.palette_visible();
            if at_edge || over || open { 1.0 } else { 0.0 }
        } else {
            1.0
        };
        self.bar_shown = if self.look.animate {
            let step = ui.ctx().input(|i| i.stable_dt).min(0.1) / 0.15;
            if target > self.bar_shown {
                (self.bar_shown + step).min(target)
            } else {
                (self.bar_shown - step).max(target)
            }
        } else {
            target
        };
        if self.bar_shown != target {
            ui.ctx().request_repaint();
        }
        self.overview_rect = None;
        self.controls_rect = None;
        if self.bar_shown <= 0.0 {
            self.bar_rect = None;
            return;
        }
        // Slide away from the edge: up for a top bar, down for a bottom one.
        let hidden = height * (1.0 - self.bar_shown);
        let offset = if bottom {
            hidden - frame.bar_offset
        } else {
            frame.bar_offset - hidden
        };
        let bar = home.translate(vec2(0.0, offset));
        self.bar_rect = Some(bar);
        let opacity = frame.shell_opacity.max(0.0);
        let focused = shell.focused();
        // The bar is lifted to the surface colour for a focused window,
        // since windows have no title bars of their own. A virtual
        // machine's window does not fill it with its label: a whole bar in
        // red reads as an alarm, and in yellow as nothing at all. Its
        // label is a pill behind the machine's name in the title instead
        // (`window_controls`), beside the border the window wears, and the
        // shell draws both, so no window can paint a label it does not
        // have.
        let fill = match focused {
            Some(_) => self
                .theme
                .surface
                .gamma_multiply(self.look.top_bar * opacity),
            None => self
                .theme
                .background
                .gamma_multiply(self.look.top_bar * opacity),
        };
        let machine = focused.and_then(|w| shell.window_machine(w));
        let ink = self.theme.foreground;
        self.frost(bar, 0, self.look.top_bar * opacity);
        ui.painter().rect_filled(bar, 0, fill);
        ui.scope_builder(
            UiBuilder::new()
                .id_salt("derisk-top-bar")
                .max_rect(bar.shrink2(vec2(10.0, 2.0)))
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.visuals_mut().override_text_color = Some(ink);
                ui.spacing_mut().item_spacing.x = 12.0;
                let overview = ui
                    .add(icons::button(ui.ctx(), "view-app-grid", 16.0, ink).frame(false))
                    .on_hover_text("Overview");
                name(ui, &overview, Role::Button, "Overview");
                self.overview_rect = Some(overview.rect);
                if std::mem::take(&mut self.focus_bar) {
                    overview.request_focus();
                }
                if overview.clicked() {
                    actions.push(Action::Overview { visible: None });
                }
                // A button beside the overview's, drawn the same way: the
                // field it replaced took a quarter of a narrow bar for a
                // hint the palette shows anyway once it opens.
                let search = prefs.search.then(|| {
                    ui.add(icons::button(ui.ctx(), "system-search", 16.0, ink).frame(false))
                        .on_hover_text("Search or ask (Super+Space)")
                });
                if let Some(search) = &search {
                    name(ui, search, Role::Button, "Search or ask");
                }
                // Where the startup's dot lands; it stays the field's focus
                // while no window has the keyboard (typing then asks).
                self.search_rect = search.as_ref().map(|s| s.rect);
                if let Some(search) = search.as_ref().filter(|_| frame.open >= 1.0)
                    && focused.is_none()
                    && !shell.palette_visible()
                {
                    ui.painter().rect_stroke(
                        search.rect.expand(3.0),
                        search.rect.height() / 2.0 + 3.0,
                        Stroke::new(2.5, self.theme.accent),
                        StrokeKind::Inside,
                    );
                }
                if search.is_some_and(|s| s.clicked()) {
                    actions.push(Action::Palette { visible: None });
                }
                let mut menus: Vec<Menu> = shell.menus.bar(focused.map(|w| w.get())).collect();
                if let Some(w) = focused {
                    self.window_controls(ui, shell, w, machine, &mut menus, ink, actions);
                }
                for menu in &menus {
                    menu_button(ui, menu, focused.map(|w| w.get()), actions);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    // The overview's clock widget shows the time and date
                    // larger, so the bar's copy steps aside while it is open.
                    let big_clock =
                        shell.overview_visible() && crate::widgets::plugins().has("clock");
                    if !big_clock {
                        let time = if prefs.clock_24h {
                            shell.clock.time_label()
                        } else {
                            shell.clock.time_label_12h()
                        };
                        ui.label(if prefs.date {
                            format!("{}  {time}", shell.clock.date_label())
                        } else {
                            time
                        });
                    }
                    if let Some(b) = shell.battery.filter(|_| prefs.battery) {
                        let battery = battery(ui, b, self.theme.foreground);
                        name(
                            ui,
                            &battery,
                            Role::Label,
                            format!(
                                "Battery {}%{}",
                                b.percent,
                                if b.charging { ", charging" } else { "" }
                            ),
                        );
                    }
                    self.indicators(ui, shell, actions);
                    self.keyboard_button(ui, shell, actions);
                    self.tray_icons(ui, shell, height, actions);
                });
            },
        );
    }

    /// The focused window's buttons and title, which its title bar had:
    /// Close, Minimize and Maximize on the left as they were, then its icon
    /// and title. The title is where the window is moved from (see
    /// [`ShellUi::title_rect`]), and a double click on it maximizes. When
    /// the first of `menus` is the app's menu named after it, a click on the
    /// title opens that menu, and it is taken out of `menus`.
    #[allow(clippy::too_many_arguments)]
    fn window_controls(
        &mut self,
        ui: &mut Ui,
        shell: &Shell,
        window: WindowId,
        machine: Option<&crate::shell::WindowMachine>,
        menus: &mut Vec<Menu>,
        ink: Color32,
        actions: &mut Vec<Action>,
    ) {
        let height = ui.available_height();
        let controls_left = ui.cursor().left();
        ui.spacing_mut().item_spacing.x = 4.0;
        for button in Button::ORDER {
            let (icon, label, shortcut) = match button {
                Button::Close => ("window-close", "Close", Shortcut::Close),
                Button::Minimize => ("window-minimize", "Minimize", Shortcut::Minimize),
                Button::Maximize => ("window-maximize", "Maximize", Shortcut::Maximize),
            };
            let hint = match self.shortcuts.get(shortcut) {
                Some(keys) => format!("{label} ({keys})"),
                None => label.to_owned(),
            };
            let response = ui
                .add(icons::button(ui.ctx(), icon, 14.0, ink).frame(false))
                .on_hover_text(hint);
            name(ui, &response, Role::Button, label);
            if response.clicked() {
                let window = Some(window.get());
                actions.push(match button {
                    Button::Close => Action::Close { window },
                    Button::Minimize => Action::Minimize { window },
                    Button::Maximize => Action::ToggleMaximize { window },
                });
            }
        }
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.add_space(8.0);
        let (app, title) = shell.window_label(window).unwrap_or_default();
        let look = shell.apps.look(app);
        let start = ui.cursor().left();
        if shell.effects.top_bar.app_name {
            let side = (height * 0.7).round();
            let (r, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
            self.paint_app_icon(ui.painter(), r, &look);
        }
        let title = if title.is_empty() { &look.name } else { title };
        // The machine's name leads the title, on a pill in its label's
        // colour, so the colour is never the only way to tell: not everyone
        // sees it, and two labels can look alike.
        if let Some(machine) = machine {
            pill(ui, &machine.name, icons::machine_colour(machine.label));
        }
        let title = match machine {
            Some(machine) => format!("[{}] {title}", machine.name),
            None => title.to_owned(),
        };
        let shown = match machine {
            Some(machine) => &title[machine.name.len() + 3..],
            None => title.as_str(),
        };
        let room = (ui.available_width() * 0.4).clamp(80.0, 480.0);
        let text = ui.add(
            egui::Label::new(RichText::new(elide(shown, room, 14.0)).strong())
                .selectable(false)
                .sense(Sense::hover()),
        );
        name(ui, &text, Role::Label, title.clone());
        // The icon, the title and the bar's height above and below them are
        // the handle, so it is not a thin strip of text to aim at.
        let handle = Rect::from_x_y_ranges(start..=text.rect.right(), ui.max_rect().y_range());
        self.controls_rect = Some(Rect::from_x_y_ranges(
            controls_left..=handle.right(),
            handle.y_range(),
        ));
        let grip = ui
            .interact(
                handle,
                Id::new("derisk-window-title"),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(egui::CursorIcon::Grab);
        if grip.double_clicked() {
            actions.push(Action::ToggleMaximize {
                window: Some(window.get()),
            });
        }
        if crate::menu::named_after(menus, &[shown, &look.name]) {
            let app = menus.remove(0);
            egui::Popup::menu(&grip).show(|ui| {
                entries(
                    ui,
                    &app.entries,
                    &mut |item| Action::ActivateMenu {
                        window: Some(window.get()),
                        item,
                    },
                    actions,
                );
            });
        }
        let at = grip.interact_pointer_pos();
        let phase = if grip.drag_started() {
            Some(TitleDragPhase::Start)
        } else if grip.drag_stopped() {
            Some(TitleDragPhase::End)
        } else if grip.dragged() {
            Some(TitleDragPhase::Move)
        } else {
            None
        };
        if let Some(phase) = phase {
            // egui starts a drag a few pixels after the press: the window
            // keeps its offset from where the press was.
            let at = match phase {
                TitleDragPhase::Start => ui.ctx().input(|i| i.pointer.press_origin()),
                _ => None,
            }
            .or(at)
            .or_else(|| ui.ctx().input(|i| i.pointer.latest_pos()));
            if let Some(at) = at {
                self.title_drags.push(TitleDrag { phase, at });
            }
        }
        ui.spacing_mut().item_spacing.x = 12.0;
    }

    /// The top bar's on-screen keyboard toggle, on touchscreens (the
    /// keyboard is in the palette everywhere else) and while it shows, so it
    /// can always be put away the way it came up.
    fn keyboard_button(&mut self, ui: &mut Ui, shell: &Shell, actions: &mut Vec<Action>) {
        if !shell.profile().touch && !shell.keyboard_visible() {
            return;
        }
        let button = ui
            .add(
                icons::button(
                    ui.ctx(),
                    "input-keyboard",
                    16.0,
                    if shell.keyboard_visible() {
                        self.theme.accent
                    } else {
                        self.theme.foreground
                    },
                )
                .frame(false),
            )
            .on_hover_text("On-screen keyboard");
        name(ui, &button, Role::Button, "On-screen keyboard");
        if button.clicked() {
            actions.push(Action::Keyboard { visible: None });
        }
    }

    /// Failed units and agent activity, as buttons that open the palette on
    /// them.
    fn indicators(&mut self, ui: &mut Ui, shell: &Shell, actions: &mut Vec<Action>) {
        // Windows that rang the bell or asked to come forward while the
        // person was elsewhere: their app's icon, ringed, until focused.
        let side = 18.0;
        for window in shell.wanting_attention() {
            let (app, title) = shell.window_label(window).unwrap_or_default();
            let look = shell.apps.look(app);
            let (r, response) = ui.allocate_exact_size(vec2(side, side), Sense::click());
            ui.painter().circle_stroke(
                r.center(),
                side * 0.65,
                Stroke::new(2.0, self.theme.accent),
            );
            self.paint_app_icon(ui.painter(), r.shrink(1.0), &look);
            let label = format!("{} wants attention: {title}", look.name);
            name(ui, &response, Role::Button, label.clone());
            if response.on_hover_text(label).clicked() {
                actions.push(Action::Focus {
                    window: window.get(),
                });
            }
        }
        // Each running machine, as a dot in its label's colour: what is
        // running beside the host, and a way to the Machines app.
        for machine in &shell.machines {
            let (r, response) = ui.allocate_exact_size(vec2(12.0, side), Sense::click());
            ui.painter()
                .circle_filled(r.center(), 5.0, icons::machine_colour(machine.label));
            ui.painter().circle_stroke(
                r.center(),
                5.0,
                Stroke::new(1.0, self.theme.foreground.gamma_multiply(0.5)),
            );
            let label = format!("{} is running", machine.name);
            name(ui, &response, Role::Button, label.clone());
            if response.on_hover_text(label).clicked() {
                actions.push(Action::Launch {
                    app: derisk_machines::APP_ID.to_owned(),
                });
            }
        }
        if shell.kept_awake {
            let awake = ui
                .add(
                    icons::button(ui.ctx(), "video-display", 14.0, self.theme.foreground)
                        .frame(false),
                )
                .on_hover_text("An app is keeping the screen on");
            name(ui, &awake, Role::Label, "An app is keeping the screen on");
        }
        let failed = (!shell.failed_units.is_empty()).then(|| {
            let n = shell.failed_units.len();
            let button = ui
                .add(
                    icons::button_with_text(
                        ui.ctx(),
                        "dialog-warning",
                        n.to_string(),
                        14.0,
                        self.theme.foreground,
                    )
                    .frame(false),
                )
                .on_hover_text("Failed user services: restart or dismiss them");
            let noun = if n == 1 { "service" } else { "services" };
            name(ui, &button, Role::Button, format!("{n} failed {noun}"));
            button
        });
        if failed.is_some_and(|b| b.clicked()) {
            self.palette.preset = Some("> failed".to_owned());
            actions.push(Action::Palette {
                visible: Some(true),
            });
        }
        // Agent activity the person has not looked at yet.
        let unseen = shell
            .conversation
            .turns()
            .filter(|t| t.id > self.palette.seen() && t.source == Source::Agent)
            .count();
        let working = shell.conversation.turns().any(|t| !t.is_settled());
        let activity = (unseen > 0 || working).then(|| {
            let button = ui
                .add(
                    if unseen > 0 {
                        icons::button_with_text(
                            ui.ctx(),
                            "tool-magic",
                            RichText::new(unseen.to_string()).color(self.theme.accent),
                            14.0,
                            self.theme.accent,
                        )
                    } else {
                        icons::button(ui.ctx(), "tool-magic", 14.0, self.theme.accent)
                    }
                    .frame(false),
                )
                .on_hover_text(if working {
                    "derisk is working on a request"
                } else {
                    "Agent activity: open the conversation"
                });
            let label = match (working, unseen) {
                (true, _) => "Agent activity, working".to_owned(),
                (false, n) => format!("Agent activity, {n} unseen"),
            };
            name(ui, &button, Role::Button, label);
            button
        });
        if activity.is_some_and(|b| b.clicked()) {
            self.palette.chat_next = true;
            actions.push(Action::Palette {
                visible: Some(true),
            });
        }
    }

    fn tray_icons(&mut self, ui: &mut Ui, shell: &Shell, bar: f32, actions: &mut Vec<Action>) {
        let generation = shell.tray.generation();
        if self.tray.as_ref().is_none_or(|(g, _)| *g != generation) {
            let textures = shell
                .tray
                .items()
                .map(|item| {
                    let image = egui::ColorImage::from_rgba_unmultiplied(
                        [item.icon.width as usize, item.icon.height as usize],
                        &item.icon.rgba,
                    );
                    ui.ctx().load_texture(
                        format!("derisk-tray-{}", item.id),
                        image,
                        TextureOptions::LINEAR,
                    )
                })
                .collect();
            self.tray = Some((generation, textures));
        }
        let size = (bar * 0.6).round();
        let textures = self
            .tray
            .as_ref()
            .map(|(_, t)| t.as_slice())
            .unwrap_or_default();
        // Right-to-left layout: reverse so items read left to right.
        for (item, tex) in shell.tray.items().zip(textures).rev() {
            let response = ui
                .add(
                    egui::Button::image(egui::Image::new((tex.id(), vec2(size, size))))
                        .frame(false),
                )
                .on_hover_text(&item.title);
            name(ui, &response, Role::Button, &item.title);
            if response.clicked() {
                actions.push(Action::ActivateTray {
                    id: item.id.clone(),
                    item: None,
                });
            }
            if !item.menu.is_empty() {
                response.context_menu(|ui| {
                    entries(
                        ui,
                        &item.menu,
                        &mut |id| Action::ActivateTray {
                            id: item.id.clone(),
                            item: Some(id),
                        },
                        actions,
                    );
                });
            }
        }
    }

    /// The command palette: a search box over [`palette::entries`] with the
    /// assistant as fallback, and the agent conversation (chat view).
    /// Notes where the notification cards are.
    pub fn set_notification_rects(&mut self, rects: Vec<Rect>) {
        self.notification_rects = rects;
    }

    /// Where the notification cards are. Hosts give them the pointer, so a
    /// click on a card never reaches the window under it.
    pub fn notification_rects(&self) -> &[Rect] {
        &self.notification_rects
    }

    /// Whether "Show anyway" was pressed on the cover since the last call.
    pub fn take_show_anyway(&mut self) -> bool {
        std::mem::take(&mut self.show_anyway)
    }

    /// Draws the privacy display's cover over what [`Shell::privacy_cover`]
    /// says someone else may be looking at: the whole screen, under a card
    /// saying why with a way past it, or each notification pop-up alone.
    /// The sheet is the theme's background and opaque: frosted glass still
    /// lets light text through to a second pair of eyes, which is what the
    /// cover is for. Above everything else the shell draws, the lock screen
    /// included.
    pub fn show_privacy_cover(&mut self, ui: &mut Ui, shell: &Shell) {
        let Some(area) = shell.privacy_cover else {
            return;
        };
        let ctx = ui.ctx().clone();
        let shown = motion::appear(&ctx, Id::new("derisk-privacy-cover"), 0.0, f(8), ease::OUT);
        let sheet = self.theme.background.to_opaque().gamma_multiply(shown);
        let muted = self.theme.foreground.gamma_multiply(0.7);
        let screen = to_rect(shell.output());
        // One area for the sheet and the card on it, so the card is always
        // drawn over its sheet.
        egui::Area::new(Id::new("derisk-privacy-cover"))
            .order(Order::Debug)
            .fixed_pos(screen.min)
            .constrain(false)
            .interactable(area == crate::privacy_display::Area::Screen)
            .show(&ctx, |ui| match area {
                crate::privacy_display::Area::Screen => {
                    // Nothing under the sheet takes a click while it shows.
                    let _ = ui.interact(screen, Id::new("derisk-privacy-sheet"), Sense::click());
                    ui.painter().rect_filled(screen, 0, sheet);
                    let width = (screen.width() - 32.0).min(360.0);
                    let at = Rect::from_center_size(screen.center(), vec2(width, 0.0));
                    ui.scope_builder(
                        UiBuilder::new().max_rect(Rect::from_x_y_ranges(
                            at.x_range(),
                            at.top() - 80.0..=screen.bottom(),
                        )),
                        |ui| {
                            ui.multiply_opacity(shown);
                            card(ui, &self.theme, |ui| {
                                ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                                    node.set_role(Role::Alert);
                                    node.set_label("Someone else may be looking");
                                });
                                ui.label(
                                    RichText::new("Someone else may be looking")
                                        .size(18.0)
                                        .strong(),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(
                                        "The camera sees a second face, so the screen is \
                                         covered until they look away.",
                                    )
                                    .color(muted),
                                );
                                ui.add_space(12.0);
                                ui.horizontal(|ui| {
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui.button("Show anyway").clicked() {
                                            self.show_anyway = true;
                                        }
                                    });
                                });
                            });
                        },
                    );
                }
                crate::privacy_display::Area::Notifications => {
                    // Each pop-up's card, at its corners; the rest of the
                    // screen stays as it is.
                    let radius = self.tokens.radius;
                    for &rect in &self.notification_rects {
                        ui.painter().rect_filled(rect, radius, sheet);
                        ui.painter().rect_stroke(
                            rect,
                            radius,
                            Stroke::new(1.0, self.theme.border.gamma_multiply(shown)),
                            StrokeKind::Inside,
                        );
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            "Hidden while someone else may be looking",
                            egui::FontId::proportional(13.0),
                            muted.gamma_multiply(shown),
                        );
                    }
                }
            });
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

fn menu_button(ui: &mut Ui, menu: &Menu, window: Option<u64>, actions: &mut Vec<Action>) {
    ui.menu_button(menu.title.as_str(), |ui| {
        entries(
            ui,
            &menu.entries,
            &mut |item| Action::ActivateMenu { window, item },
            actions,
        );
    });
}

fn entries(
    ui: &mut Ui,
    list: &[MenuEntry],
    make: &mut dyn FnMut(String) -> Action,
    actions: &mut Vec<Action>,
) {
    for entry in list {
        match entry {
            MenuEntry::Item {
                id,
                label,
                shortcut,
                enabled,
            } => {
                let mut button = egui::Button::new(label.as_str());
                if let Some(hint) = shortcut {
                    button = button.shortcut_text(hint.as_str());
                }
                if ui.add_enabled(*enabled, button).clicked() {
                    actions.push(make(id.clone()));
                    ui.close();
                }
            }
            MenuEntry::Submenu { label, entries: e } => {
                ui.menu_button(label.as_str(), |ui| entries(ui, e, make, actions));
            }
            MenuEntry::Separator => {
                ui.separator();
            }
        }
    }
}

/// Paints the desktop wallpaper: a vertical gradient with a soft accent glow
/// and the derisk mark in the lower right corner.
pub fn paint_wallpaper(painter: &Painter, screen: Rect, theme: &Theme) {
    let top = Color32::from_rgb(17, 24, 39);
    let bottom = Color32::from_rgb(30, 27, 75);
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(screen.left_top(), top);
    mesh.colored_vertex(screen.right_top(), top);
    mesh.colored_vertex(screen.left_bottom(), bottom);
    mesh.colored_vertex(screen.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
    painter.add(egui::Shape::mesh(glow_mesh(screen, theme.accent)));
    let mark = screen.right_bottom() - vec2(64.0, 56.0);
    painter.circle_filled(mark, 18.0, theme.accent.gamma_multiply(0.35));
    painter.text(
        mark,
        Align2::CENTER_CENTER,
        "d",
        FontId::proportional(22.0),
        theme.background.gamma_multiply(0.9),
    );
}

/// The wallpaper's glow: twelve faint accent circles, each smaller than the
/// last, around a point right of and below the centre. Painted as twelve
/// circles it covered the screen almost three times over every frame, more
/// than everything else on an idle desktop together, so it is one mesh of
/// rings instead, each ring the colour those circles stacked to there, and
/// every pixel is drawn once.
fn glow_mesh(screen: Rect, accent: Color32) -> egui::Mesh {
    const CIRCLES: usize = 12;
    const SEGMENTS: usize = 128;
    let glow = screen.center() + vec2(screen.width() * 0.22, screen.height() * 0.18);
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
        glow + vec2(t.cos(), t.sin()) * r
    };
    let mut mesh = egui::Mesh::default();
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
                center + vec2(a.cos(), a.sin()) * RING_RADIUS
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
        let to = field.map_or(vec2(DOT, DOT), |f| f.size() + vec2(6.0, 6.0));
        let size = vec2(DOT, DOT) + (to - vec2(DOT, DOT)) * frame.open;
        painter.rect_filled(
            Rect::from_center_size(pos2(x, y), size * frame.dot_scale),
            DOT,
            theme.accent.gamma_multiply(1.0 - frame.open),
        );
    }
}

mod gpui_bar;
