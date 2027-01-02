//! The System page: updates, the security report, Secure Boot, virtual
//! machines and the factory reset. None is derisk's own setting.

use derisk_system_settings::system::{Cadence, Check};
use derisk_words::{Words, t};
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Measure, Spinner, Tokens};

use crate::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn system(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let ui = self.app.system_ui();
        ui.update();
        let Some(snapshot) = ui.current().cloned() else {
            return Spinner::new().into_any_element();
        };
        let parts = vec![
            self.updates(snapshot.cadence, cx),
            self.report(snapshot.report.as_deref(), cx),
            self.secure_boot(snapshot.secure_boot.as_ref(), cx),
            self.machines(cx),
            self.factory_reset(&snapshot.reset, cx),
        ];
        div()
            .flex()
            .flex_col()
            .gap(Measure::space(24.0))
            .children(parts)
            .into_any_element()
    }

    fn updates(&mut self, cadence: Option<&'static str>, cx: &mut Context<Self>) -> AnyElement {
        let mut parts = vec![Self::heading(t!("Updates")).into_any_element()];
        let Some(current) = cadence else {
            parts.push(
                Frame::note(
                    cx,
                    t!("This system does not offer a choice of releases to update to."),
                )
                .into_any_element(),
            );
            return Self::section(parts).into_any_element();
        };
        let ui = self.app.system_ui();
        let pending = ui.switching_to();
        let error = ui.cadence_error().map(str::to_owned);
        for cadence in Cadence::offered(current) {
            let selected = pending.unwrap_or(current) == cadence.id;
            let row = Frame::list_row(cx, format!("cadence-{}", cadence.id), selected)
                .h_auto()
                .px(Measure::space(10.0))
                .py(Measure::space(8.0))
                .flex_col()
                .items_start()
                .child(Words::of(cadence.name));
            parts.push(if pending.is_none() {
                row.on_click(cx.listener(move |this, _, _, cx| {
                    let other = (cadence.id != current).then_some(cadence);
                    this.app.system_ui().choose(other);
                    cx.notify();
                }))
                .into_any_element()
            } else {
                row.opacity(0.5).into_any_element()
            });
        }
        if pending.is_some() {
            parts.push(
                self.working(t!("Changing which releases this machine updates to…"), cx)
                    .into_any_element(),
            );
        } else if let Some(error) = error {
            parts.push(Self::failure(cx, error).into_any_element());
        }
        Self::section(parts).into_any_element()
    }

    fn report(&mut self, report: Option<&[Check]>, cx: &mut Context<Self>) -> AnyElement {
        let Some(checks) = report else {
            let parts = vec![
                Self::heading(t!("Security report")).into_any_element(),
                Frame::note(cx, t!("This system has no security report.")).into_any_element(),
            ];
            return Self::section(parts).into_any_element();
        };
        let failed = checks.iter().filter(|c| !c.passed).count();
        let verdict = if failed == 0 {
            t!("All %{count} checks passed.", count = checks.len())
        } else {
            t!(
                "%{failed} of %{count} checks did not pass.",
                failed,
                count = checks.len()
            )
        };
        let again = Button::new(t!("Check again"))
            .variant(ButtonVariant::Outline)
            .enabled(!self.app.system_ui().reading())
            .on_click(cx.listener(|this, _, _, cx| {
                this.app.system_ui().check_again();
                cx.notify();
            }));
        let head = Frame::actions("report-verdict", t!("Security report"), [again]);
        let mut parts = vec![head.detail(verdict).into_any_element()];
        // Failures first: they are what someone can act on.
        let mut sorted: Vec<&Check> = checks.iter().collect();
        sorted.sort_by_key(|c| c.passed);
        let t = Tokens::get(cx);
        for check in sorted {
            let (verdict, colour) = if check.passed {
                (t!("passed"), t.primary)
            } else {
                (t!("did not pass"), t.destructive)
            };
            parts.push(
                div()
                    .flex()
                    .flex_col()
                    .child(Frame::stated(
                        check.summary.clone(),
                        div().text_color(colour).child(verdict),
                    ))
                    .children(
                        (!check.passed)
                            .then(|| Frame::note(cx, check.description.clone()).w_full()),
                    )
                    .into_any_element(),
            );
        }
        Self::section(parts).into_any_element()
    }

    fn machines(&mut self, cx: &mut Context<Self>) -> AnyElement {
        Self::section(vec![
            Self::heading(t!("Virtual machines")).into_any_element(),
            Self::line(Self::check(
                cx,
                "machines-show",
                t!("Show them"),
                self.app.settings.machines.show,
                |s, on| s.machines.show = on,
            ))
            .into_any_element(),
        ])
        .into_any_element()
    }
}
