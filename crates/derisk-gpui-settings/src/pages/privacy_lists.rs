//! What the Privacy page's lists are made of: stacked rows, the privacy
//! display's apps, the indexed folders, and fields that add to a list.

use derisk_words::t;
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Styled, div, px};

use crate::{SettingsWindow, field::Field};

impl SettingsWindow {
    /// `parts` one under the other, filling the control column.
    pub(super) fn stack(parts: Vec<AnyElement>) -> Div {
        div()
            .w_full()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(6.0))
            .children(parts)
    }

    /// A line of explanation as an element.
    pub(super) fn small(cx: &gpui::App, text: &'static str) -> AnyElement {
        derisk_gpui_kit::frame::Frame::note(cx, text)
            .w_full()
            .into_any_element()
    }

    pub(super) fn privacy_display(&mut self, cx: &mut Context<Self>) -> Div {
        let d = self.app.settings.privacy_display.clone();
        let mut parts = vec![
            Self::check(
                cx,
                "pd",
                t!("Cover the screen when someone else is looking"),
                d.enabled,
                |s, v| s.privacy_display.enabled = v,
            )
            .into_any_element(),
            Self::small(
                cx,
                t!(
                    "While one of the conditions below holds, the camera looks for a second face. \
                 Pictures stay in memory and are never saved or sent anywhere."
                ),
            ),
        ];
        if d.enabled {
            parts.push(
                Self::check(
                    cx,
                    "pd-pw",
                    t!("When a password is asked for"),
                    d.when.passwords,
                    |s, v| {
                        s.privacy_display.when.passwords = v;
                    },
                )
                .into_any_element(),
            );
            parts.push(
                Self::check(
                    cx,
                    "pd-n",
                    t!("Over notification pop-ups"),
                    d.when.notifications,
                    |s, v| {
                        s.privacy_display.when.notifications = v;
                    },
                )
                .into_any_element(),
            );
            parts.push(
                Self::check(
                    cx,
                    "pd-max",
                    t!("Maximum protection: also dim the screen"),
                    d.maximum,
                    |s, v| s.privacy_display.maximum = v,
                )
                .into_any_element(),
            );
            parts.push(
                div()
                    .child(t!("When one of these apps is in use:"))
                    .into_any_element(),
            );
            for (i, id) in d.apps.iter().enumerate() {
                parts.push(Self::removable(
                    cx,
                    ("pd-app", i),
                    id.clone(),
                    move |this| {
                        this.app.settings.privacy_display.apps.remove(i);
                    },
                ));
            }
            parts.push(self.adder(cx, Field::NewApp, "pd-add", |text, this| {
                let ok = !text.is_empty()
                    && !text.contains([',', '/'])
                    && !this.app.settings.privacy_display.apps.contains(&text);
                if ok {
                    this.app.settings.privacy_display.apps.push(text);
                }
                ok
            }));
        }
        self.row(t!("Privacy display"), Self::stack(parts))
    }

    pub(super) fn file_search(&mut self, cx: &mut Context<Self>) -> Div {
        let search = self.app.settings.search.clone();
        let mut parts = vec![
            Self::check(
                cx,
                "index",
                t!("Index my files for search"),
                search.index,
                |s, v| {
                    s.search.index = v;
                },
            )
            .into_any_element(),
            Self::small(
                cx,
                t!(
                    "The palette searches the names and text of your files, PDFs and office \
                 documents included. Off deletes the index; files are then not found at all."
                ),
            ),
        ];
        if search.index {
            for (i, folder) in search.folders.iter().enumerate() {
                parts.push(Self::removable(
                    cx,
                    ("folder", i),
                    folder.display().to_string(),
                    move |this| {
                        this.app.settings.search.folders.remove(i);
                    },
                ));
            }
            parts.push(
                self.adder(cx, Field::NewFolder, "folder-add", |text, this| {
                    let folder = std::path::PathBuf::from(text.trim());
                    let ok = folder.is_absolute()
                        && !folder.to_string_lossy().contains(',')
                        && !this.app.settings.search.folders.contains(&folder);
                    if ok {
                        this.app.settings.search.folders.push(folder);
                    }
                    ok
                }),
            );
            parts.push(Self::small(cx, t!("Your home folder is always indexed.")));
        }
        self.row(t!("File search"), Self::stack(parts))
    }
}
