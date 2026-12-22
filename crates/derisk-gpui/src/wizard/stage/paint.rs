//! The scene's pieces as elements.

use derisk_scene::{Colour, Frame, Piece};
use gpui::{
    AnyElement, App, Div, FontWeight, Hsla, ImageSource, IntoElement, ObjectFit, ParentElement,
    PathBuilder, Rgba, Styled, StyledImage as _, Window, canvas, div, img, linear_color_stop,
    linear_gradient, point, px, relative,
};

use super::Pictures;

/// Turns pieces into elements, with the pictures they need.
pub struct Painter<'a> {
    pub pictures: &'a mut Pictures,
    pub beat: u32,
}

impl Painter<'_> {
    /// A scene's colour as GPUI's.
    pub fn colour(colour: Colour) -> Hsla {
        let [r, g, b] = [colour.r, colour.g, colour.b].map(|v| v / 255.0);
        Rgba { r, g, b, a: 1.0 }.into()
    }

    fn place(frame: Frame) -> Div {
        div()
            .absolute()
            .left(px(frame.x))
            .top(px(frame.y))
            .w(px(frame.w))
            .h(px(frame.h))
    }

    /// The pieces, each over the last.
    pub fn all(&mut self, pieces: &[Piece], window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        pieces
            .iter()
            .filter_map(|piece| self.one(piece, window, cx))
            .collect()
    }

    fn one(&mut self, piece: &Piece, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        Some(match piece {
            Piece::Fill {
                frame,
                top,
                bottom,
                radius,
                opacity,
            } => {
                let place = Self::place(*frame).rounded(px(*radius)).opacity(*opacity);
                let (top, bottom) = (Self::colour(*top), Self::colour(*bottom));
                let filled = if top == bottom {
                    place.bg(top)
                } else {
                    let stops = (linear_color_stop(top, 0.0), linear_color_stop(bottom, 1.0));
                    place.bg(linear_gradient(180.0, stops.0, stops.1))
                };
                filled.into_any_element()
            }
            Piece::Picture {
                name,
                frame,
                opacity,
                draw,
            } => {
                let scale = window.scale_factor();
                let image = self.pictures.get((name, draw), *frame, scale, cx)?;
                Self::place(*frame)
                    .opacity(*opacity)
                    .child(
                        img(ImageSource::Render(image))
                            .size_full()
                            .object_fit(ObjectFit::Fill),
                    )
                    .into_any_element()
            }
            Piece::Fish(fish) => {
                let (image, side) = self.pictures.salmon(fish, self.beat, window, cx)?;
                let (x, y) = (fish.at.0 - side / 2.0, fish.at.1 - side / 2.0);
                img(ImageSource::Render(image))
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .size(px(side))
                    .into_any_element()
            }
            Piece::Line {
                points,
                width,
                colour,
                opacity,
            } => Self::line(
                points.clone(),
                *width,
                Self::colour(*colour).opacity(*opacity),
            ),
            Piece::Words {
                at,
                size,
                text,
                colour,
            } => div()
                .absolute()
                .left(px(at.0))
                .top(px(at.1 - size / 2.0))
                .text_size(px(*size))
                .line_height(relative(1.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(Self::colour(*colour))
                .child(text.clone())
                .into_any_element(),
            Piece::Within(frame, pieces) => Self::place(*frame)
                .overflow_hidden()
                .children(self.all(pieces, window, cx))
                .into_any_element(),
        })
    }

    fn line(points: Vec<(f32, f32)>, width: f32, colour: Hsla) -> AnyElement {
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let mut path = PathBuilder::stroke(px(width));
                for (i, (x, y)) in points.iter().enumerate() {
                    let at = bounds.origin + point(px(*x), px(*y));
                    if i == 0 {
                        path.move_to(at);
                    } else {
                        path.line_to(at);
                    }
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, colour);
                }
            },
        )
        .absolute()
        .size_full()
        .into_any_element()
    }
}
