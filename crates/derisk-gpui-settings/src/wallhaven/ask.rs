//! Asking Wallhaven, off the window's thread.

use derisk_nearest::Nearest as _;
use derisk_settings_model::Wallpaper;
use derisk_wallhaven::{Picture, Search};
use gpui::{Context, Focusable as _, Window};

use super::Wallhaven;
use crate::{SettingsWindow, field::Field, thumbs::Thumb};

impl SettingsWindow {
    /// Whether the keyboard is in the field for Wallhaven.
    pub(crate) fn in_wallhaven(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let field = self.field(Field::Wallhaven, cx);
        field.focus_handle(cx).is_focused(window)
    }

    /// Looks for what is typed, and shows that instead.
    pub(crate) fn search_wallhaven(&mut self, window: &Window, cx: &mut Context<Self>) {
        let scale = window.scale_factor();
        let screen = window.display(cx).map(|display| {
            let size = display.bounds().size;
            [size.width, size.height].map(|side| (f32::from(side) * scale).nearest())
        });
        let words = self.typed(Field::Wallhaven, cx);
        self.wallhaven.clear(cx);
        self.wallhaven.place.scroll_to_bottom();
        self.ask_wallhaven(Search::new(words, self.wallhaven.order, screen), cx);
    }

    /// Adds the next page to what is shown.
    pub(crate) fn more_wallhaven(&mut self, cx: &mut Context<Self>) {
        let seed = self.wallhaven.found.seed.clone();
        if let Some(next) = self.wallhaven.search.as_ref().map(|s| s.next(seed)) {
            self.ask_wallhaven(next, cx);
        }
    }

    fn ask_wallhaven(&mut self, search: Search, cx: &mut Context<Self>) {
        self.wallhaven.searching = true;
        self.wallhaven.failed = None;
        let client = self.wallhaven.client.clone();
        self.wallhaven.asking = Some(cx.spawn(async move |this, cx| {
            let (asking, asked) = (client.clone(), search.clone());
            let asked = cx
                .background_executor()
                .spawn(async move { asking.search(&asked) });
            let answer = asked.await;
            let Ok(pictures) = this.update(cx, |this, cx| {
                cx.notify();
                let first = search.page == 1;
                let new = this.wallhaven.answered(search, answer);
                if first {
                    this.wallhaven.show_found();
                }
                new
            }) else {
                return;
            };
            let (tx, rx) = async_channel::unbounded();
            // Ends by itself once nobody listens: a send fails then.
            std::thread::spawn(move || {
                client.previews(&pictures, |picture, preview| {
                    let preview = preview.ok().and_then(Wallhaven::thumb);
                    let preview = preview.unwrap_or(Thumb::Failed);
                    tx.send_blocking((picture.id.clone(), preview)).is_ok()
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
        self.wallhaven.keeping = Some(picture.id.clone());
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
