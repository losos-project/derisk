//! What the Privacy page's lists are made of: the privacy
//! display's apps, the indexed folders, and fields that add to a list.

use derisk_words::t;
use gpui::{Context, IntoElement, ParentElement, div};
use mcsapi_components_gpui::Collapsible;

use crate::{SettingsWindow, field::Field};

impl SettingsWindow {
    pub(super) fn privacy_display(&mut self, cx: &mut Context<Self>) -> Collapsible {
        let d = self.app.settings.privacy_display.clone();
        let cover = Self::check(
            cx,
            "pd",
            t!("Cover the screen when someone else is looking"),
            d.enabled,
            |s, v| s.privacy_display.enabled = v,
        );
        let mut parts = Vec::new();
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
        Self::category("onlookers", t!("Onlookers"), d.enabled, cover).children(parts)
    }

    pub(super) fn file_search(&mut self, cx: &mut Context<Self>) -> Collapsible {
        let search = self.app.settings.search.clone();
        let index = Self::check(cx, "index", t!("Keep an index"), search.index, |s, v| {
            s.search.index = v;
        });
        let mut parts = Vec::new();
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
        }
        Self::category("search", t!("Search"), search.index, index).children(parts)
    }
}
