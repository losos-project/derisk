//! Loading a picture for the window to draw.

use derisk_words::t;
use std::{future::Future, path::PathBuf, sync::Arc};

use derisk_viewer::Kind;
use gpui::{
    App, Asset as _, ImageAssetLoader, ImageCacheError, Pixels, RenderImage, Resource,
    SMOOTH_SVG_SCALE_FACTOR,
};
use image::{Frame, RgbaImage, imageops};

/// A picture, decoded.
pub(super) struct Picture {
    /// Its pixels, or fewer of them when it is too large to draw whole.
    pub(super) image: Arc<RenderImage>,
    /// Its size in its own pixels.
    pub(super) size: [f32; 2],
}

impl Picture {
    /// The longest side every driver draws, llvmpipe included.
    const LONGEST: u32 = 8192;

    /// Reads and decodes the picture at `path`, by what is in it and not by
    /// its name. Nothing is done until the future runs.
    pub(super) fn load(
        path: PathBuf,
        cx: &mut App,
    ) -> impl Future<Output = Result<Self, String>> + Send + 'static {
        let svg = Kind::of(&path) == Some(Kind::Svg);
        let image = ImageAssetLoader::load(Resource::Path(path.into()), cx);
        async move {
            let image = image.await.map_err(|error| Self::why(&error, svg))?;
            // GPUI draws drawings larger than they are, to be smooth.
            let density = if svg { SMOOTH_SVG_SCALE_FACTOR } else { 1.0 };
            Self::new(image, density).ok_or_else(|| t!("It has no pixels.").to_owned())
        }
    }

    /// What to say about a file that cannot be shown. GPUI takes one it does
    /// not know for a drawing, whose errors mean nothing for a photo.
    fn why(error: &ImageCacheError, svg: bool) -> String {
        match error {
            ImageCacheError::Usvg(_) if !svg => {
                t!("The file is damaged, or not a kind of picture this app knows.").to_owned()
            }
            ImageCacheError::Io(error) => error.to_string(),
            _ => t!("The file is damaged: %{error}", error),
        }
    }

    /// `image`, which has `density` pixels for each of the picture's own.
    fn new(image: Arc<RenderImage>, density: f32) -> Option<Self> {
        let size = image.size(0);
        let [width, height] = [size.width, size.height].map(u32::from);
        if width == 0 || height == 0 {
            return None;
        }
        let image = if width.max(height) > Self::LONGEST {
            Arc::new(Self::shrunk(&image, width, height)?)
        } else {
            image
        };
        let size = [width, height].map(|side| f32::from(Pixels::from(side)) / density);
        Some(Self { image, size })
    }

    /// The first frame, small enough to draw. A web page captured from top
    /// to bottom is easily longer than that.
    fn shrunk(image: &RenderImage, width: u32, height: u32) -> Option<RenderImage> {
        let pixels = image.as_bytes(0)?.to_vec();
        let whole = RgbaImage::from_raw(width, height, pixels)?;
        let longest = u64::from(width.max(height));
        let side = |side: u32| {
            let side = u64::from(side) * u64::from(Self::LONGEST) / longest;
            u32::try_from(side).unwrap_or(Self::LONGEST).max(1)
        };
        let small = imageops::thumbnail(&whole, side(width), side(height));
        Some(RenderImage::new(vec![Frame::new(small)]))
    }
}
