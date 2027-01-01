//! The Image Viewer as a GPUI view.
//!
//! The folder's pictures and the zoom come from `derisk-viewer`; this loads
//! the open picture and draws it in the shared frame.

mod menus;
mod parts;
mod picture;
mod pointer;
mod render;

use derisk_words::t;
use std::{io, path::PathBuf};

use derisk_gpui_kit::{RightClick, glyph::Glyphs, menus::Menus};
use derisk_viewer::{Gallery, Step, Zoom};
use gpui::{AppContext as _, Context, FocusHandle, ScrollHandle, Subscription, Task, Window};

use picture::Picture;
use pointer::Grab;

/// What is where the picture goes.
enum Shown {
    /// Nothing yet: the first picture is loading.
    Loading,
    /// The picture.
    Picture(Picture),
    /// Why there is none.
    Failed(String),
}

/// The Image Viewer window's root view.
pub struct Viewer {
    gallery: io::Result<Option<Gallery>>,
    shown: Shown,
    zoom: Zoom,
    scroll: ScrollHandle,
    grab: Option<Grab>,
    focus: FocusHandle,
    right_click: RightClick,
    glyphs: Glyphs,
    loading: Task<()>,
    _keyboard: Subscription,
}

impl Viewer {
    /// The viewer on the picture at `path`, on the newest one of the folder
    /// there, or on the newest screenshot without one.
    pub fn new(path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let gallery = path.map_or_else(
            || {
                let home = derisk_sys::env::var_os("HOME").map(PathBuf::from);
                Ok(home.and_then(|home| Gallery::at_home(&home)))
            },
            |path| Gallery::open(&path),
        );
        let focus = cx.focus_handle();
        Self::bind_keys(cx);
        let keyboard = Menus::keep_keyboard(focus.clone(), window, cx);
        let mut viewer = Self {
            gallery,
            shown: Shown::Loading,
            zoom: Zoom::Fit,
            scroll: ScrollHandle::new(),
            grab: None,
            focus,
            right_click: RightClick::default(),
            glyphs: Glyphs::default(),
            loading: Task::ready(()),
            _keyboard: keyboard,
        };
        viewer.load(window, cx);
        viewer
    }

    /// The pictures, when there are any.
    fn gallery(&self) -> Option<&Gallery> {
        self.gallery.as_ref().ok()?.as_ref()
    }

    /// Opens another picture of the folder.
    fn turn(&mut self, step: Step, window: &mut Window, cx: &mut Context<Self>) {
        if let Ok(Some(gallery)) = &mut self.gallery
            && gallery.turn(step)
        {
            self.load(window, cx);
        }
    }

    /// Loads the open picture off the window's thread. The one before it
    /// stays until then, so that turning does not flash.
    fn load(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.gallery().map(|gallery| gallery.current().to_owned()) else {
            window.set_window_title(t!("Image Viewer"));
            return;
        };
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        window.set_window_title(&name);
        let picture = Picture::load(path, cx);
        self.loading = cx.spawn_in(window, async move |this, cx| {
            let picture = cx.background_spawn(picture).await;
            let _ = this.update_in(cx, |this, window, cx| this.show(picture, window, cx));
        });
        cx.notify();
    }

    /// Shows what was loaded, all of it in the window, and gives back the
    /// memory of the one before it.
    fn show(
        &mut self,
        picture: Result<Picture, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let shown = picture.map_or_else(Shown::Failed, Shown::Picture);
        if let Shown::Picture(before) = std::mem::replace(&mut self.shown, shown) {
            cx.drop_image(before.image, Some(window));
        }
        self.zoom = Zoom::Fit;
        self.grab = None;
        cx.notify();
    }
}
