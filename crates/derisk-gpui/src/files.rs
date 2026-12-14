//! Files as a GPUI view.
//!
//! Browsing, selection, the clipboard and the trash come from
//! `derisk-files`; this draws them in the shared frame.

use std::path::PathBuf;

use derisk_files::{Browser, ClipboardOp, FilesApp, Kind, PromptKind, SortKey, fs_ops};
use gpui::{
    AnyElement, ClickEvent, Context, Entity, Focusable, InteractiveElement, IntoElement,
    ParentElement, Render, StatefulInteractiveElement, Styled, Subscription, Window, div,
    prelude::*, px,
};
use mcsapi_components_gpui::{
    Button, ButtonSize, ButtonVariant, Checkbox, ErrorAlert, Input, TextInput, Tokens,
    ui::{Icon, IconName, IconSize},
};

use crate::frame::{self, Page};

/// The Files window's root view.
pub struct Files {
    app: FilesApp,
    location: Entity<TextInput>,
    filter: Entity<TextInput>,
    prompt: Entity<TextInput>,
    _subscriptions: Vec<Subscription>,
}

impl Files {
    /// Files on the folder `dir`, or on the home directory without one.
    pub fn new(dir: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let app = match dir {
            Some(dir) => FilesApp::new(Browser::new(dir), Box::new(derisk_files::xdg_open)),
            None => FilesApp::default(),
        };
        let location = cx.new(|cx| TextInput::new(cx).with_text(app.location.as_str()));
        let filter = cx.new(|cx| TextInput::new(cx).placeholder("Filter"));
        let prompt = cx.new(TextInput::new);
        let subscriptions = vec![
            cx.observe(&location, |this: &mut Self, input, cx| {
                this.app.location = input.read(cx).text().to_owned();
                cx.notify();
            }),
            cx.observe(&filter, |this: &mut Self, input, cx| {
                if let Some(browser) = &mut this.app.browser {
                    browser.filter = input.read(cx).text().to_owned();
                }
                cx.notify();
            }),
            cx.observe(&prompt, |this: &mut Self, input, cx| {
                if let Some(prompt) = &mut this.app.prompt {
                    prompt.text = input.read(cx).text().to_owned();
                }
                cx.notify();
            }),
            // Enter submits the field that has the focus and Escape closes
            // the prompt. The fields bind Enter themselves, so catch the
            // keystroke before bindings are matched.
            {
                let this = cx.entity().downgrade();
                cx.intercept_keystrokes(move |event, window, cx| {
                    let key = event.keystroke.key.as_str();
                    if (key != "enter" && key != "escape") || event.keystroke.modifiers.modified() {
                        return;
                    }
                    let _ = this.update(cx, |this, cx| {
                        if this.key(key == "enter", window, cx) {
                            cx.stop_propagation();
                        }
                    });
                })
            },
        ];
        window.set_window_title("Files");
        Self {
            app,
            location,
            filter,
            prompt,
            _subscriptions: subscriptions,
        }
    }

    /// Handles Enter (`enter`) or Escape in the field that has the focus.
    /// Whether the view used the key.
    fn key(&mut self, enter: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.app.prompt.is_some() {
            if enter {
                self.app.submit_prompt();
            } else {
                self.app.prompt = None;
            }
            self.sync(cx);
            return true;
        }
        if enter && self.location.focus_handle(cx).is_focused(window) {
            let target = PathBuf::from(&self.app.location);
            self.app.go(|b| b.navigate(target));
            self.sync(cx);
            return true;
        }
        false
    }

    /// Puts the app's location and prompt text in their fields after a
    /// change that did not come from typing.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let location = self.app.location.clone();
        self.location.update(cx, |input, cx| {
            if input.text() != location {
                input.set_text(location, cx);
            }
        });
        if let Some(prompt) = &self.app.prompt {
            let text = prompt.text.clone();
            self.prompt.update(cx, |input, cx| {
                if input.text() != text {
                    input.set_text(text, cx);
                }
            });
        }
        cx.notify();
    }

    fn action(&mut self, action: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.app.run_action(Some(action));
        self.sync(cx);
        if self.app.prompt.is_some() {
            self.prompt.update(cx, |input, cx| input.focus(window, cx));
        }
    }

    fn moves(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(browser) = &self.app.browser else {
            return Vec::new();
        };
        let (back, forward) = (browser.can_go_back(), browser.can_go_forward());
        let tool = |cx: &mut Context<Self>,
                    id: &'static str,
                    enabled: bool,
                    step: fn(&mut Browser) -> std::io::Result<()>| {
            Button::new(id)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .enabled(enabled)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.app.go(step);
                    this.sync(cx);
                }))
                .into_any_element()
        };
        vec![
            tool(cx, "Back", back, Browser::go_back),
            tool(cx, "Forward", forward, Browser::go_forward),
            tool(cx, "Up", true, Browser::go_up),
            tool(cx, "Refresh", true, Browser::refresh),
        ]
    }

    fn sidebar(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let cwd = self.app.browser.as_ref().map(|b| b.cwd().to_owned());
        let mut entries = Vec::new();
        for (index, (_, label, path)) in self.app.places().enumerate() {
            let open = cwd.as_ref() == Some(&path);
            let target = path.clone();
            entries.push(
                frame::nav_entry(cx, ("place", index), label, open)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.app.open_place(&target);
                        this.sync(cx);
                    }))
                    .into_any_element(),
            );
        }
        frame::navigation(cx, phone, "Places", entries).into_any_element()
    }

    fn listing(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let Some(browser) = &self.app.browser else {
            return frame::empty(cx, "No folder open", "Choose a place on the left.")
                .into_any_element();
        };
        let t = Tokens::get(cx);
        let (key, descending) = browser.sort();
        let arrow = if descending { "▲ " } else { "▼ " };
        let mut header = div()
            .flex()
            .items_center()
            .h(px(34.0))
            .px(px(8.0))
            .border_b_1()
            .border_color(t.border)
            .text_size(px(13.0))
            .font_weight(gpui::FontWeight::MEDIUM);
        for (label, column) in [
            ("Name", SortKey::Name),
            ("Size", SortKey::Size),
            ("Modified", SortKey::Modified),
        ] {
            if phone && column == SortKey::Size {
                continue;
            }
            let mark = if key == column { arrow } else { "" };
            let cell = div()
                .id(label)
                .px(px(4.0))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(browser) = &mut this.app.browser {
                        browser.sort_by(column);
                    }
                    cx.notify();
                }))
                .child(format!("{mark}{label}"));
            header = header.child(match column {
                SortKey::Name => cell.flex_1().min_w_0().into_any_element(),
                SortKey::Size => cell.w(px(80.0)).flex_none().into_any_element(),
                SortKey::Modified => cell.w(px(136.0)).flex_none().into_any_element(),
            });
        }
        let mut list = div()
            .id("listing")
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_y_scroll();
        for (index, entry) in browser.visible().enumerate() {
            let selected = browser.is_selected(&entry.path);
            let icon = match (entry.kind, entry.symlink) {
                (Kind::Directory, _) => IconName::Folder,
                (_, true) => IconName::Link,
                _ => IconName::File,
            };
            let ink = if entry.is_hidden() {
                t.muted_foreground
            } else {
                t.foreground
            };
            let size = match entry.kind {
                Kind::Directory => "—".to_owned(),
                _ => fs_ops::human_size(entry.size),
            };
            let modified = entry.modified.map_or_else(
                || "—".to_owned(),
                |t| fs_ops::timestamp(t)[..16].replace('T', " "),
            );
            let path = entry.path.clone();
            let cell = |text: String| {
                div()
                    .px(px(4.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(text)
            };
            let mut row = frame::list_row(cx, ("entry", index), selected)
                .px(px(8.0))
                .text_color(ink)
                .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                    if event.click_count() >= 2 {
                        this.app.activate(&path);
                    } else if let Some(browser) = &mut this.app.browser {
                        let modifiers = event.modifiers();
                        browser.select(&path, modifiers.control || modifiers.shift);
                    }
                    this.sync(cx);
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(Icon::new(icon).size(IconSize::Small))
                        .child(cell(entry.name.clone())),
                );
            if !phone {
                row = row.child(cell(size).w(px(80.0)).flex_none());
            }
            row = row.child(cell(modified).w(px(136.0)).flex_none());
            list = list.child(row);
        }
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(header)
            .child(list)
            .into_any_element()
    }

    fn prompt_row(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let prompt = self.app.prompt.as_ref()?;
        let label = match prompt.kind {
            PromptKind::NewFolder => "Folder name",
            PromptKind::NewFile => "File name",
            PromptKind::Rename(_) => "New name",
        };
        Some(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().child(label))
                .child(div().flex_1().child(Input::new(&self.prompt)))
                .child(Button::new("OK").on_click(cx.listener(|this, _, _, cx| {
                    this.app.submit_prompt();
                    this.sync(cx);
                })))
                .child(
                    Button::new("Cancel")
                        .variant(ButtonVariant::Outline)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.prompt = None;
                            cx.notify();
                        })),
                )
                .into_any_element(),
        )
    }

    fn action_bar(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let (selected, can_trash, clipboard) =
            self.app.browser.as_ref().map_or((0, false, false), |b| {
                (
                    b.selection().len(),
                    b.trash().is_some(),
                    b.clipboard().is_some(),
                )
            });
        let status = self
            .app
            .status
            .as_ref()
            .filter(|_| self.app.error.is_none())
            .map(|status| {
                div()
                    .text_color(t.primary)
                    .child(status.clone())
                    .into_any_element()
            });
        let outline = |label: &'static str| Button::new(label).variant(ButtonVariant::Outline);
        let buttons = vec![
            Button::new("New folder")
                .on_click(cx.listener(|this, _, window, cx| this.action("folder", window, cx)))
                .into_any_element(),
            outline("New file")
                .on_click(cx.listener(|this, _, window, cx| this.action("file", window, cx)))
                .into_any_element(),
            outline("Rename")
                .enabled(selected == 1)
                .on_click(cx.listener(|this, _, window, cx| this.action("rename", window, cx)))
                .into_any_element(),
            outline("Copy")
                .enabled(selected > 0)
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(browser) = &mut this.app.browser {
                        browser.set_clipboard(ClipboardOp::Copy);
                    }
                    cx.notify();
                }))
                .into_any_element(),
            outline("Cut")
                .enabled(selected > 0)
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(browser) = &mut this.app.browser {
                        browser.set_clipboard(ClipboardOp::Cut);
                    }
                    cx.notify();
                }))
                .into_any_element(),
            outline("Paste")
                .enabled(clipboard)
                .on_click(cx.listener(|this, _, window, cx| this.action("paste", window, cx)))
                .into_any_element(),
            Button::new("Move to trash")
                .variant(ButtonVariant::Destructive)
                .enabled(selected > 0 && can_trash)
                .on_click(cx.listener(|this, _, window, cx| this.action("trash", window, cx)))
                .into_any_element(),
        ];
        if phone {
            // A phone has no room for the line beside the buttons.
            let bar = frame::action_bar(cx, status.into_iter().collect(), Vec::new());
            return div()
                .flex_none()
                .child(bar)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .px(px(12.0))
                        .py(px(8.0))
                        .children(buttons),
                )
                .into_any_element();
        }
        frame::action_bar(cx, status.into_iter().collect(), buttons).into_any_element()
    }
}

impl Render for Files {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phone = frame::is_phone(window);
        let summary = self.app.browser.as_ref().map(|b| {
            let clip = match b.clipboard() {
                Some((ClipboardOp::Copy, p)) => format!(" · {} to copy", p.len()),
                Some((ClipboardOp::Cut, p)) => format!(" · {} to move", p.len()),
                None => String::new(),
            };
            format!(
                "{} items · {} selected{clip}",
                b.visible().count(),
                b.selection().len()
            )
        });
        let hidden = self.app.browser.as_ref().map(|b| b.show_hidden);
        let error = self.app.error().map(|error| {
            ErrorAlert::new(error).on_dismiss(cx.listener(|this, _: &(), _, cx| {
                this.app.error = None;
                this.app.status = None;
                cx.notify();
            }))
        });
        let mut controls = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(div().flex_1().min_w_0().child(Input::new(&self.location)))
            .child(
                div()
                    .w(px(if phone { 120.0 } else { 200.0 }))
                    .child(Input::new(&self.filter)),
            );
        if let (false, Some(hidden)) = (phone, hidden) {
            controls = controls.child(
                Checkbox::new("hidden", hidden)
                    .label("Hidden files")
                    .on_change(cx.listener(|this, shown: &bool, _, cx| {
                        if let Some(browser) = &mut this.app.browser {
                            browser.show_hidden = *shown;
                        }
                        cx.notify();
                    })),
            );
        }
        let moves = self.moves(cx);
        let content = div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(frame::header(
                cx,
                phone,
                self.app.title_of_cwd(),
                summary.unwrap_or_default(),
                moves,
            ))
            .child(controls)
            .children(self.prompt_row(cx))
            .children(error)
            .child(
                frame::card(cx)
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(self.listing(phone, cx)),
            );
        let page = Page::new().wide().show(phone, content);
        let sidebar = self.sidebar(phone, cx);
        let body = if phone {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(sidebar)
                .child(page)
        } else {
            div().size_full().flex().child(sidebar).child(page)
        };
        frame::root(cx)
            .child(div().flex_1().min_h_0().child(body))
            .child(self.action_bar(phone, cx))
    }
}
