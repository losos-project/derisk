//! Wallhaven on the Wallpaper page: what was searched for and found.

mod ask;

use std::collections::HashMap;

use derisk_settings::Page;
use derisk_settings_model::Thumbnail;
use derisk_wallhaven::{Answer, Client, Fault, Order, Picture, Search};
use gpui::{Context, ScrollHandle, Subscription, Task, Window, px};

use super::{
    SettingsWindow,
    thumbs::{Thumb, Thumbs},
};

/// What the page knows of Wallhaven. Nothing, until the person searches.
pub(super) struct Wallhaven {
    client: Client,
    pub(super) order: Order,
    /// The search whose pictures are shown, at the last page asked for.
    search: Option<Search>,
    pub(super) found: Answer,
    previews: HashMap<String, Thumb>,
    pub(super) searching: bool,
    /// The picture being downloaded.
    pub(super) keeping: Option<String>,
    pub(super) failed: Option<String>,
    /// Where the page is scrolled to.
    pub(super) place: ScrollHandle,
    /// The search and the download under way; a new one ends the old.
    asking: Option<Task<()>>,
    getting: Option<Task<()>>,
    _enter: Subscription,
}

impl Wallhaven {
    pub(super) fn new(window: &Window, cx: &mut Context<SettingsWindow>) -> Self {
        let (this, window) = (cx.weak_entity(), window.window_handle());
        // The field has an action of its own for Enter, which comes before
        // key listeners, so this is asked before either.
        let enter = cx.intercept_keystrokes(move |event, here, cx| {
            let plain = !event.keystroke.modifiers.modified();
            if event.keystroke.key != "enter" || !plain || here.window_handle() != window {
                return;
            }
            let _ = this.update(cx, |this, cx| {
                let on_page = this.app.page == Page::Wallpaper;
                if on_page && this.in_wallhaven(here, cx) {
                    this.search_wallhaven(here, cx);
                    cx.stop_propagation();
                }
            });
        });
        Self {
            client: Client::default(),
            order: Order::default(),
            search: None,
            found: Answer::default(),
            previews: HashMap::new(),
            searching: false,
            keeping: None,
            failed: None,
            place: ScrollHandle::new(),
            asking: None,
            getting: None,
            _enter: enter,
        }
    }

    /// The preview of `picture`, as far as it has come.
    pub(super) fn preview(&self, picture: &Picture) -> Thumb {
        let preview = self.previews.get(&picture.id);
        preview.cloned().unwrap_or(Thumb::Loading)
    }

    /// Lets go of what was found.
    fn clear(&mut self, cx: &mut gpui::App) {
        self.found = Answer::default();
        for (_, preview) in self.previews.drain() {
            if let Thumb::Ready(picture) = preview {
                cx.drop_image(picture, None);
            }
        }
    }
}

impl Wallhaven {
    /// The height of the search and of the spinner under it.
    const ROW: f32 = 90.0;

    /// Scrolls so that what a search found shows, and the search over it.
    /// Until now the search was the last thing on the page, at its end.
    fn show_found(&self) {
        if self.found.pictures.is_empty() {
            self.place.scroll_to_bottom();
            return;
        }
        let mut at = self.place.offset();
        at.y -= self.place.bounds().size.height - px(Self::ROW);
        self.place.set_offset(at);
    }

    /// Takes the answer to `search`, and says which pictures are new.
    fn answered(&mut self, search: Search, answer: Result<Answer, Fault>) -> Vec<Picture> {
        self.searching = false;
        let mut answer = match answer {
            Ok(answer) => answer,
            Err(fault) => {
                self.fail(&fault);
                return Vec::new();
            }
        };
        self.search = Some(search);
        // Pictures move down a page as others are added in front of them.
        let old = std::mem::take(&mut self.found.pictures);
        answer
            .pictures
            .retain(|new| old.iter().all(|old| old.id != new.id));
        let new = answer.pictures.clone();
        answer.pictures.splice(0..0, old);
        self.found = answer;
        new
    }

    /// Says what went wrong, and logs why.
    fn fail(&mut self, fault: &Fault) {
        tracing::warn!("Wallhaven: {fault:?}");
        self.failed = Some(fault.to_string());
    }

    fn thumb(preview: image::RgbImage) -> Option<Thumb> {
        let size = [preview.width() as usize, preview.height() as usize];
        Thumbs::render(Thumbnail {
            rgba: image::DynamicImage::from(preview).into_rgba8().into_raw(),
            size,
            source: size,
        })
    }

    /// Whether a search was answered and found nothing.
    pub(super) fn is_empty(&self) -> bool {
        let answered = self.search.is_some() && !self.searching && self.failed.is_none();
        answered && self.found.pictures.is_empty()
    }
}
