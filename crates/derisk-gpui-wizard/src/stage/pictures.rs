//! The scene's pictures as textures: drawn once, off the main thread.

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::Arc,
};

use derisk_nearest::Nearest;
use derisk_scene::{Draw, Fish, Frame, Pixels, Salmon};
use gpui::{App, RenderImage, SvgSize, Window, size};

/// Which picture, how many pixels wide and tall.
type Key = (String, i32, i32);

/// The pictures drawn, or `None` for one being drawn.
type Drawn = Rc<RefCell<HashMap<Key, Option<Arc<RenderImage>>>>>;

/// The salmon as it was last turned.
struct Turned {
    beat: u32,
    degrees: i16,
    image: Arc<RenderImage>,
}

/// Every picture a stage has.
#[derive(Default)]
pub struct Pictures {
    drawn: Drawn,
    salmon: Rc<RefCell<HashMap<u32, Option<Salmon>>>>,
    turned: HashMap<u32, Turned>,
    wanted: HashSet<Key>,
    pending: Rc<Cell<usize>>,
}

impl Pictures {
    fn key(name: &str, frame: Frame, scale: f32) -> Key {
        let pixels = |length: f32| (length * scale).round().max(1.0).nearest();
        (name.to_owned(), pixels(frame.w), pixels(frame.h))
    }

    /// The picture `name`, once it is drawn; asking for it has it drawn.
    pub fn get(
        &mut self,
        (name, draw): (&str, &Draw),
        frame: Frame,
        scale: f32,
        cx: &mut App,
    ) -> Option<Arc<RenderImage>> {
        let key = Self::key(name, frame, scale);
        self.wanted.insert(key.clone());
        if let Some(image) = self.drawn.borrow().get(&key) {
            return image.clone();
        }
        self.drawn.borrow_mut().insert(key.clone(), None);
        let (renderer, draw, drawn) = (cx.svg_renderer(), draw.clone(), self.drawn.clone());
        let pixels = size(key.1.into(), key.2.into());
        let drawing = cx.background_executor().spawn(async move {
            let svg = renderer.parse_svg(draw().as_bytes())?;
            renderer.render_parsed(&svg, SvgSize::ExactSize(pixels))
        });
        let pending = self.pending.clone();
        pending.update(|n| n + 1);
        cx.spawn(async move |cx| {
            match drawing.await {
                Ok(image) => {
                    drawn.borrow_mut().insert(key, Some(image));
                }
                Err(error) => tracing::warn!("drawing {}: {error}", key.0),
            }
            pending.update(|n| n - 1);
            cx.update(App::refresh_windows);
        })
        .detach();
        None
    }

    /// Whether any is still being drawn; one that cannot be is not.
    pub fn drawing(&self) -> bool {
        self.pending.get() > 0
    }

    /// Forgets the pictures nobody asked for since the last call.
    pub fn sweep(&mut self, window: &mut Window, cx: &mut App) {
        let wanted = std::mem::take(&mut self.wanted);
        let mut drawn = self.drawn.borrow_mut();
        let old: Vec<Key> = drawn
            .iter()
            .filter(|(key, image)| image.is_some() && !wanted.contains(*key))
            .map(|(key, _)| key.clone())
            .collect();
        for key in old {
            if let Some(Some(image)) = drawn.remove(&key) {
                cx.drop_image(image, Some(window));
            }
        }
    }

    /// The salmon turned to where it swims, and how wide its square is.
    pub fn salmon(
        &mut self,
        fish: &Fish,
        beat: u32,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<(Arc<RenderImage>, f32)> {
        let scale = window.scale_factor();
        let length: u32 = (fish.length * scale).round().max(8.0).nearest();
        self.load(length, cx);
        let loaded = self.salmon.borrow();
        let salmon = loaded.get(&length)?.as_ref()?;
        let beat = beat % Salmon::FRAMES;
        let degrees: i16 = fish.angle.to_degrees().round().nearest();
        let fresh = self
            .turned
            .get(&length)
            .is_some_and(|t| t.beat == beat && t.degrees == degrees);
        if !fresh {
            let angle = f32::from(degrees).to_radians();
            let image = Self::image(salmon.turned(beat, angle, fish.shadow))?;
            let now = Turned {
                beat,
                degrees,
                image,
            };
            if let Some(old) = self.turned.insert(length, now) {
                cx.drop_image(old.image, Some(window));
            }
        }
        let image = self.turned.get(&length)?.image.clone();
        let side: f32 = image.size(0).width.0.nearest();
        Some((image, side / scale))
    }

    /// Reads the salmon's frames `length` pixels long, once.
    fn load(&self, length: u32, cx: &mut App) {
        if self.salmon.borrow().contains_key(&length) {
            return;
        }
        self.salmon.borrow_mut().insert(length, None);
        let salmon = self.salmon.clone();
        let reading = cx
            .background_executor()
            .spawn(async move { Salmon::new(length) });
        let pending = self.pending.clone();
        pending.update(|n| n + 1);
        cx.spawn(async move |cx| {
            match reading.await {
                Ok(read) => {
                    salmon.borrow_mut().insert(length, Some(read));
                }
                Err(error) => tracing::warn!("reading the salmon: {error}"),
            }
            pending.update(|n| n - 1);
            cx.update(App::refresh_windows);
        })
        .detach();
    }

    /// The pixels as GPUI keeps them, blue first.
    fn image(mut pixels: Pixels) -> Option<Arc<RenderImage>> {
        for pixel in pixels.rgba.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        let buffer = image::RgbaImage::from_raw(pixels.side, pixels.side, pixels.rgba)?;
        Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
    }
}
