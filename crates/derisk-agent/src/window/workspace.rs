//! The code view: the project's first folder as a tree, and a file open in
//! an editor beside it.

use derisk_nearest::Nearest;
use derisk_words::t;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use mcsapi_components_gpui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, ScrollArea, Separator, Textarea, Tokens,
};

use super::{Agent, fields::Field, nav::Nav};
use crate::code::TreeRow;

impl Agent {
    pub(super) fn code_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let root = self
            .project()
            .and_then(|project| project.folders.first().cloned());
        self.code.set_root(root);
        let Some(root) = self.code.root().map(std::path::Path::to_owned) else {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .child(Nav::title(cx, t!("No folder to show")))
                .child(Nav::note(
                    cx,
                    t!("Add a folder to the project and its files show up here."),
                ))
                .into_any_element();
        };
        let rows: Vec<AnyElement> = self
            .code
            .rows()
            .into_iter()
            .enumerate()
            .map(|(index, row)| self.tree_row(index, &row, cx))
            .collect();
        let tree = div()
            .w(px(220.0))
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(Nav::small_note(cx, root.display().to_string()))
            .child(ScrollArea::down("code-tree").children(rows));
        div()
            .size_full()
            .flex()
            .gap(px(12.0))
            .child(tree)
            .child(div().flex_1().min_w_0().child(self.editor(cx)))
            .into_any_element()
    }

    fn tree_row(&self, index: usize, row: &TreeRow, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let selected = self
            .code
            .open
            .as_ref()
            .is_some_and(|open| open.path == row.path);
        let (arrow, icon) = match (row.is_dir, row.expanded) {
            (true, true) => ("⏷", Nav::folder_icon(cx, &self.glyphs)),
            (true, false) => ("⏵", Nav::folder_icon(cx, &self.glyphs)),
            (false, _) => ("", Nav::file_icon(cx, &self.glyphs, &row.path)),
        };
        let (path, is_dir) = (row.path.clone(), row.is_dir);
        let depth: f32 = row.depth.nearest();
        div()
            .id(("code-row", index))
            .flex_none()
            .pl(px(depth * 12.0))
            .flex()
            .items_center()
            .gap(px(4.0))
            .cursor_pointer()
            .text_color(if selected {
                t.foreground
            } else {
                t.muted_foreground
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                if is_dir {
                    this.code.toggle(&path);
                } else {
                    this.open_code_file(path.clone(), cx);
                }
                cx.notify();
            }))
            .child(div().flex_none().w(px(12.0)).child(arrow))
            .child(icon)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .child(row.name.clone()),
            )
            .into_any_element()
    }

    /// Opens a file in the editor, with its text in the field.
    fn open_code_file(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        let result = self.code.open_file(path);
        self.report(result);
        let (text, read_only) = match &self.code.open {
            Some(open) => (open.text.clone(), open.read_only.is_some()),
            None => (String::new(), true),
        };
        self.forms.code.update(cx, |input, cx| {
            input.set_disabled(read_only);
            input.set_text(text, cx);
        });
    }

    fn editor(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(open) = &self.code.open else {
            return div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(Nav::note(cx, t!("Pick a file on the left.")))
                .into_any_element();
        };
        let name = open
            .path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let dirty = open.dirty();
        let badge = match &open.read_only {
            Some(reason) => {
                Some(Badge::new(t!("Read-only: %{reason}", reason)).variant(BadgeVariant::Outline))
            }
            None if dirty => Some(Badge::new(t!("Unsaved")).variant(BadgeVariant::Secondary)),
            None => None,
        };
        let header = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(Nav::file_icon(cx, &self.glyphs, &open.path))
            .child(Nav::title(cx, name))
            .children(badge)
            .child(div().flex_1())
            .children(dirty.then(|| {
                Button::new(t!("Revert"))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let saved = this.code.open.as_ref().map(|open| open.saved.clone());
                        if let Some(saved) = saved {
                            Field::put(&this.forms.code, &saved, cx);
                        }
                    }))
            }))
            .child(
                Button::new(t!("Save"))
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Sm)
                    .enabled(dirty)
                    .on_click(cx.listener(|this, _, _, cx| this.save_code(cx))),
            );
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(header)
            .child(Separator::horizontal())
            .child(
                ScrollArea::both("code-editor")
                    .child(Textarea::new(&self.forms.code).rows(30).wide()),
            )
            .into_any_element()
    }

    pub(super) fn save_code(&mut self, cx: &mut Context<Self>) {
        let result = self.code.save();
        self.report(result);
        cx.notify();
    }
}
