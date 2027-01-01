//! Wallhaven on the Wallpaper page: what was searched for and found.

mod ask;

use std::collections::HashMap;

use derisk_settings::Page;
use derisk_settings_model::Thumbnail;
use derisk_wallhaven::{Answer, Client, Fault, Order, Picture, Search};
use gpui::{Context, ScrollAnchor, ScrollHandle, Subscription, Task, Window};

use super::{
    SettingsWindow,
    thumbs::{Thumb, Thumbs},
};

/// What the page knows of Wallhaven. Nothing, until the person searches.
pub(super) struct Wallhaven {
    client: Client,
    order: Order,
    /// The search whose pictures are shown, at the last page asked for.
    search: Option<Search>,
    found: Answer,
    previews: HashMap<String, Thumb>,
    searching: bool,
    /// The picture being downloaded.
    keeping: Option<String>,
    failed: Option<String>,
    /// Where the page is scrolled to.
    place: ScrollHandle,
    /// The search, which goes to the top of the page with what it finds.
    top: ScrollAnchor,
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
        let place = ScrollHandle::new();
        Self {
            client: Client::default(),
            order: Order::default(),
            search: None,
            found: Answer::default(),
            previews: HashMap::new(),
            searching: false,
            keeping: None,
            failed: None,
            top: ScrollAnchor::for_handle(place.clone()),
            place,
            asking: None,
            getting: None,
            _enter: enter,
        }
    }

    /// Where the page is scrolled to.
    pub(super) const fn place(&self) -> &ScrollHandle {
        &self.place
    }

    /// The search, which goes to the top of the page with what it finds.
    pub(super) const fn top(&self) -> &ScrollAnchor {
        &self.top
    }

    /// Which pictures come first.
    pub(super) const fn order(&self) -> Order {
        self.order
    }

    /// Has the next search show others first.
    pub(super) const fn sort(&mut self, order: Order) {
        self.order = order;
    }

    /// What was found so far.
    pub(super) const fn found(&self) -> &Answer {
        &self.found
    }

    /// Whether an answer is waited for.
    pub(super) const fn searching(&self) -> bool {
        self.searching
    }

    /// Whether `picture` is being downloaded.
    pub(super) fn keeps(&self, picture: &Picture) -> bool {
        self.keeping.as_deref() == Some(picture.id())
    }

    /// What went wrong last.
    pub(super) fn failed(&self) -> Option<&str> {
        self.failed.as_deref()
    }

    /// The preview of `picture`, as far as it has come.
    pub(super) fn preview(&self, picture: &Picture) -> Thumb {
        let preview = self.previews.get(picture.id());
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
    /// Takes the answer to `search`, and says which pictures are new.
    fn answered(&mut self, search: Search, answer: Result<Answer, Fault>) -> Vec<Picture> {
        self.searching = false;
        match answer {
            Ok(answer) => {
                self.search = Some(search);
                self.found.join(answer)
            }
            Err(fault) => {
                self.fail(&fault);
                Vec::new()
            }
        }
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
        answered && self.found.pictures().is_empty()
    }
}
