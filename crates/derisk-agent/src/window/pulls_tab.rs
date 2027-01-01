//! The pull requests tab: the open pull or merge requests of each of the
//! project's folders, from their origin remotes.

use derisk_gpui_kit::frame::Frame;
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div, px};
use mcsapi_components_gpui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Empty, ScrollArea, Spinner, Tokens,
};

use super::{Agent, FolderPulls, Page, fields::Field, nav::Nav};
use derisk_agent_core::forge::{Forge, ForgeRepo, PullRequest};

impl Agent {
    pub(super) fn pulls_tab(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if self.pulls_project != self.project_id && !self.pulls_loading {
            self.refresh_pulls();
        }
        let refresh = if self.pulls_loading {
            div().child(Spinner::new())
        } else {
            div().child(
                Button::new(t!("Refresh"))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.refresh_pulls();
                        cx.notify();
                    })),
            )
        };
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .child(div().min_w_0().child(Nav::note(
                cx,
                t!("From each project folder's origin remote."),
            )))
            .child(refresh);
        let body = match &self.pulls {
            None => div().into_any_element(),
            Some(pulls) if pulls.is_empty() => Empty::new(t!("No folders"))
                .icon("⑂")
                .description(t!(
                    "Add a repository folder to the project to see its pull or merge requests."
                ))
                .into_any_element(),
            Some(pulls) => {
                let folders: Vec<AnyElement> = pulls
                    .iter()
                    .enumerate()
                    .map(|(index, folder)| Self::folder_pulls(index, folder, cx))
                    .collect();
                ScrollArea::down("pulls-scroll")
                    .bar_outside(Frame::BESIDE)
                    .gap(px(10.0))
                    .children(folders)
                    .into_any_element()
            }
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(header)
            .child(div().flex_1().min_h_0().child(body))
            .into_any_element()
    }

    fn folder_pulls(index: usize, folder: &FolderPulls, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        match &folder.result {
            Err(error) => div()
                .child(
                    div()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(folder.folder.display().to_string()),
                )
                .child(div().text_color(t.muted_foreground).child(error.clone()))
                .into_any_element(),
            Ok((repo, items)) => {
                let rows: Vec<AnyElement> = items
                    .iter()
                    .enumerate()
                    .map(|(row, pull)| Self::pull_card((index, row), repo, pull, cx))
                    .collect();
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(Badge::new(repo.forge.name()).variant(BadgeVariant::Secondary))
                            .child(
                                div()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child(format!("{}/{}", repo.host, repo.path)),
                            ),
                    )
                    .children((items.is_empty()).then(|| {
                        Nav::note(
                            cx,
                            match repo.forge {
                                Forge::GitLab => t!("No open merge requests."),
                                Forge::GitHub | Forge::Forgejo => t!("No open pull requests."),
                            },
                        )
                    }))
                    .children(rows)
                    .into_any_element()
            }
        }
    }

    fn pull_card(
        id: (usize, usize),
        repo: &ForgeRepo,
        pull: &PullRequest,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let sigil = repo.forge.sigil();
        let prompt = format!(
            "Review {} {sigil}{} \"{}\" ({}). Check out its branch {}, read the diff, run what tests you can, and tell me what needs to change before it merges.",
            repo.forge.noun(),
            pull.number,
            pull.title,
            pull.url,
            pull.branch
        );
        let url = pull.url.clone();
        let key = id.0 * 1000 + id.1;
        Frame::group()
            .pt(px(8.0))
            .child(
                div()
                    .flex()
                    .gap(px(6.0))
                    .child(Nav::note(cx, format!("{sigil}{}", pull.number)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(pull.title.clone()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .children(
                        pull.draft
                            .then(|| Badge::new(t!("draft")).variant(BadgeVariant::Outline)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(Nav::small_note(
                                cx,
                                format!("{} · {}", pull.author, pull.branch),
                            )),
                    )
                    .child(
                        Button::new(t!("Review"))
                            .id(("review", key))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                Field::put(&this.forms.composer, &prompt, cx);
                                this.page = Page::NewChat;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new(t!("Open"))
                            .id(("open", key))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let result = Agent::open_external(&url);
                                this.report(result);
                                cx.notify();
                            })),
                    ),
            )
            .into_any_element()
    }
}
