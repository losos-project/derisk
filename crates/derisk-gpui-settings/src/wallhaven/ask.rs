//! Asking Wallhaven, off the window's thread.

use derisk_nearest::Nearest as _;
use derisk_settings_model::Wallpaper;
use derisk_wallhaven::{Picture, Search};
use gpui::{App, Context, Focusable as _, Window};

use super::Wallhaven;
use crate::{SettingsWindow, field::Field, thumbs::Thumb};

impl SettingsWindow {
    /// Whether the keyboard is in the field for Wallhaven.
    pub(crate) fn in_wallhaven(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let field = self.field(Field::Wallhaven, cx);
        field.focus_handle(cx).is_focused(window)
    }

    /// Looks for what is typed, and shows that instead.
    pub(crate) fn search_wallhaven(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let words = self.typed(Field::Wallhaven, cx);
        let screen = Self::screen(window, cx);
        self.wallhaven.clear(cx);
        self.wallhaven.top.scroll_to(window, cx);
        self.ask_wallhaven(Search::new(words, self.wallhaven.order, screen), window, cx);
    }

    /// The largest screen in pixels: the wallpaper is on all of them. Not the
    /// window's, which GPUI does not know on Wayland until a resize. A Wayland
    /// screen is measured in whole scales, rounded up.
    fn screen(window: &Window, cx: &App) -> Option<[u32; 2]> {
        let scale = window.scale_factor().ceil();
        let screens = cx.displays().into_iter().map(|display| {
            let size = display.bounds().size;
            [size.width, size.height].map(|side| (f32::from(side) * scale).nearest())
        });
        screens.max_by_key(|[width, height]: &[u32; 2]| u64::from(*width) * u64::from(*height))
    }

    /// Adds the next page to what is shown.
    pub(crate) fn more_wallhaven(&mut self, window: &Window, cx: &mut Context<Self>) {
        let seed = self.wallhaven.found.seed();
        if let Some(next) = self.wallhaven.search.as_ref().map(|s| s.next(seed)) {
            self.ask_wallhaven(next, window, cx);
        }
    }

    fn ask_wallhaven(&mut self, search: Search, window: &Window, cx: &mut Context<Self>) {
        self.wallhaven.searching = true;
        self.wallhaven.failed = None;
        let client = self.wallhaven.client.clone();
        self.wallhaven.asking = Some(cx.spawn_in(window, async move |this, cx| {
            let (asking, asked) = (client.clone(), search.clone());
            let asked = cx
                .background_executor()
                .spawn(async move { asking.search(&asked) });
            let answer = asked.await;
            let Ok(pictures) = this.update_in(cx, |this, window, cx| {
                cx.notify();
                if search.is_first() {
                    this.wallhaven.top.scroll_to(window, cx);
                }
                this.wallhaven.answered(search, answer)
            }) else {
                return;
            };
            let (tx, rx) = async_channel::unbounded();
            // Ends by itself once nobody listens: a send fails then.
            std::thread::spawn(move || {
                client.previews(&pictures, |picture, preview| {
                    let preview = preview.ok().and_then(Wallhaven::thumb);
                    let preview = preview.unwrap_or(Thumb::Failed);
                    tx.send_blocking((picture.id().to_owned(), preview)).is_ok()
                });
            });
            while let Ok((id, preview)) = rx.recv().await {
                let shown = this.update(cx, |this, cx| {
                    this.wallhaven.previews.insert(id, preview);
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
            }
        }));
        cx.notify();
    }

    /// Downloads `picture` and makes it the background to be saved.
    pub(crate) fn keep_wallhaven(&mut self, picture: Picture, cx: &mut Context<Self>) {
        let Some(folder) = Wallpaper::folder() else {
            return;
        };
        self.wallhaven.keeping = Some(picture.id().to_owned());
        self.wallhaven.failed = None;
        let client = self.wallhaven.client.clone();
        self.wallhaven.getting = Some(cx.spawn(async move |this, cx| {
            let executor = cx.background_executor();
            let kept = executor.spawn(async move { client.keep(&picture, &folder) });
            let kept = kept.await;
            this.update(cx, |this, cx| {
                this.wallhaven.keeping = None;
                match kept {
                    Ok(path) => {
                        // It is listed with the files found from now on.
                        this.found = None;
                        this.app.settings.wallpaper.path.clone_from(&path);
                        this.type_into(Field::Path, path.display().to_string(), cx);
                    }
                    Err(fault) => this.wallhaven.fail(&fault),
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}
