//! The page that shows a problem report before it is sent, asks for the
//! person's own words, and then shows the sign-in code and the issue.

use derisk_report::{Report, Reporting};
use derisk_words::t;
use gpui::{App, Hsla, ParentElement, Styled, div};
use mcsapi_components_gpui::{Alert, AlertVariant, Measure, ScrollArea, Tokens};

use super::{Field, alarm, busy, notice, qr, scrolling};
use derisk_gpui_kit::frame::Frame;

/// The report page's body.
#[derive(Clone, Copy, Debug)]
pub struct ReportPage {
    /// The colour of what is read first.
    pub strong: Hsla,
    /// Whether an error is filled, for a page on a picture.
    pub filled: bool,
}

impl ReportPage {
    /// The size of what is read first, and of the rest.
    const BODY: f32 = 14.0;
    const TEXT: f32 = 13.0;
    /// Between two things: the 3 px after anything, and 8 more.
    const GAP: f32 = 11.0;

    /// What `report` shows for where it is; `note` is the person's field.
    pub fn element(self, report: &Report, note: &Field, cx: &App) -> ScrollArea {
        let t = Tokens::get(cx);
        let (mono, _) = Frame::monospace(cx);
        let strong = self.strong;
        let mut page = ScrollArea::down("report-page")
            .gap(Measure::space(Self::GAP))
            .text_size(Measure::text(Self::TEXT));
        match &report.state {
            Reporting::Writing => return page.child(busy(t!("Writing the report…"))),
            Reporting::Starting => {
                return page.child(busy(t!("Asking GitHub for a sign-in code…")));
            }
            Reporting::SignIn {
                uri,
                code,
                qr: code_qr,
            } => {
                page = page
                    .child(div().text_size(Measure::text(Self::BODY)).child(t!(
                        "On a phone or another computer, open %{uri} and enter this code:",
                        uri
                    )))
                    .child(
                        div()
                            .font_family(mono)
                            .text_size(Measure::text(32.0))
                            .text_color(strong)
                            .child(code.clone()),
                    );
                if let Some(code_qr) = code_qr {
                    page = page.child(qr(code_qr, 200.0));
                }
                return page.child(busy(t!(
                    "The report is sent as soon as you approve it there."
                )));
            }
            Reporting::Sent {
                url,
                existing,
                qr: url_qr,
            } => {
                let said = if *existing {
                    t!("Someone already reported this problem, so the report was added to theirs.")
                } else {
                    t!("Reported. Thank you: the developers can see what went wrong.")
                };
                page = page
                    .child(
                        div()
                            .text_size(Measure::text(Self::BODY))
                            .text_color(strong)
                            .child(said),
                    )
                    .child(div().font_family(mono).child(url.clone()));
                if let Some(url_qr) = url_qr {
                    page = page.child(qr(url_qr, 200.0));
                }
                return page;
            }
            Reporting::Failed(message) => {
                let error = if self.filled {
                    alarm(&t, message.clone())
                } else {
                    let error = Alert::new(message.clone());
                    div().child(error.variant(AlertVariant::Destructive))
                };
                page = page.child(div().text_size(Measure::text(Self::BODY)).child(error));
            }
            Reporting::Ready => {}
        }
        let Some((repository, title, body)) = &report.written else {
            return page;
        };
        page.child(div().text_size(Measure::text(Self::BODY)).child(notice(
            &t,
            t!("This opens an issue in %{repository} on GitHub with the text below. It is public, so MAC and IP addresses are left out. Nothing is sent until you sign in to GitHub and approve it.", repository),
        )))
        .child(note.element(&t))
        .child(
            div().flex_1().min_h(Measure::control(80.0)).child(scrolling(
                "report-text",
                div()
                    .flex()
                    .flex_col()
                    .gap(Measure::space(4.0))
                    .child(div().text_color(strong).child(title.clone()))
                    .child(
                        div()
                            .font_family(Frame::monospace(cx).0)
                            .text_size(Measure::text(12.0))
                            .child(body.clone()),
                    ),
            )),
        )
    }
}
