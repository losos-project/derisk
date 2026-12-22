//! App icons and Papirus's symbolic icons; see [`derisk_icons`], which the
//! core apps share with the shell. The painting here is for the parts of the
//! shell the compositor still draws with egui.

use std::path::Path;

pub use derisk_icons::*;
use mcsapi_ui::egui::{
    self, Align2, Atom, Color32, ColorImage, Context, FontId, Id, Painter, Pos2, Rect, Response,
    RichText, Sense, TextureHandle, TextureOptions, Ui, WidgetInfo, WidgetText, WidgetType, pos2,
    vec2,
};

/// The colour a machine's windows and its row are marked with.
pub fn machine_colour(label: derisk_machines::Label) -> Color32 {
    let [r, g, b] = label.rgb();
    Color32::from_rgb(r, g, b)
}

/// [`derisk_icons::load`], as the picture egui uploads.
pub fn load(path: &Path, size: u32) -> Option<ColorImage> {
    let image = derisk_icons::load(path, size)?;
    Some(ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    ))
}

/// Decodes an icon as a white mask: only its shape survives, so painting it
/// with a tint gives a greyscale icon in the theme's own text color whatever
/// colors the file uses.
pub fn load_mask(path: &Path, size: u32) -> Option<ColorImage> {
    let mut image = load(path, size)?;
    for pixel in &mut image.pixels {
        *pixel = Color32::from_white_alpha(pixel.a());
    }
    Some(image)
}

/// Pixels symbolic icons are decoded at: up to 24 points at 2x.
const SYMBOLIC_PX: u32 = 48;

/// Symbolic icon `name` as a texture of `ctx`, or `None` when no Papirus
/// theme has it. Each egui context (the chrome, each title bar, each app)
/// has its own textures, so each decodes and uploads an icon once.
pub fn texture(ctx: &Context, name: &str) -> Option<TextureHandle> {
    let id = Id::new(("derisk-symbolic-icon", generation(), name));
    if let Some(cached) = ctx.data(|d| d.get_temp::<Option<TextureHandle>>(id)) {
        return cached;
    }
    let texture = find_action(name)
        .and_then(|path| load_mask(&path, SYMBOLIC_PX))
        .map(|image| {
            ctx.load_texture(
                format!("derisk-symbolic-icon:{name}"),
                image,
                TextureOptions::LINEAR,
            )
        });
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    texture
}

/// Paints symbolic icon `name` into `r` in `color`: the Papirus icon, else
/// its [`glyph`] at the same size.
pub fn paint(painter: &Painter, r: Rect, name: &str, color: Color32) {
    match texture(painter.ctx(), name) {
        Some(texture) => {
            painter.image(
                texture.id(),
                r,
                Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                color,
            );
        }
        None => {
            painter.text(
                r.center(),
                Align2::CENTER_CENTER,
                glyph(name),
                FontId::proportional(r.height()),
                color,
            );
        }
    }
}

/// Symbolic icon `name` as a widget `size` points square, laid out like a
/// label.
pub fn show(ui: &mut Ui, name: &str, size: f32, color: Color32) -> Response {
    let (r, response) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    paint(ui.painter(), r, name, color);
    response
}

/// Symbolic icon `name`, `size` points square in `color`, as an atom that
/// egui buttons, selectable labels and menu items take beside text.
pub fn atom<'a>(ctx: &Context, name: &str, size: f32, color: Color32) -> Atom<'a> {
    match texture(ctx, name) {
        Some(texture) => egui::Image::new((texture.id(), vec2(size, size)))
            .tint(color)
            .into(),
        None => RichText::new(glyph(name)).size(size).color(color).into(),
    }
}

/// A button showing symbolic icon `name`, framed like any other button;
/// `.frame(false)` makes it a bare icon. Name it for screen readers with
/// [`tool`] or `Response::widget_info`: it has no text for them to read.
pub fn button<'a>(ctx: &Context, name: &str, size: f32, color: Color32) -> egui::Button<'a> {
    egui::Button::new(atom(ctx, name, size, color))
}

/// A button with symbolic icon `name` before `text`.
pub fn button_with_text<'a>(
    ctx: &Context,
    name: &str,
    text: impl Into<WidgetText>,
    size: f32,
    color: Color32,
) -> egui::Button<'a> {
    egui::Button::new((atom(ctx, name, size, color), text.into()))
}

/// A toolbar button: symbolic icon `name` in the text color, with `label`
/// as its tooltip and as the name screen readers read.
pub fn tool(ui: &mut Ui, enabled: bool, name: &str, label: &str) -> Response {
    let color = ui.visuals().text_color();
    let response = ui
        .add_enabled(enabled, button(ui.ctx(), name, 16.0, color))
        .on_hover_text(label);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label));
    response
}
