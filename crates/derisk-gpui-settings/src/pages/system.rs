//! The System page: updates, the security report, Secure Boot, virtual
//! machines and the factory reset. None is derisk's own setting.

use derisk_system_settings::system::{CADENCES, Check};
use derisk_words::{Words, t};
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Spinner, Tokens};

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
            .gap(px(24.0))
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
        parts.push(
            Frame::note(
                cx,
                t!("Which releases this machine updates to. Changing it asks for an administrator's \
                 password. A slower choice keeps the version you have until it has a newer one."),
            )
            .w_full()
            .into_any_element(),
        );
        let ui = self.app.system_ui();
        let pending = ui.switching_to();
        let error = ui.cadence_error().map(str::to_owned);
        for cadence in &CADENCES {
            let selected = pending.unwrap_or(current) == cadence.id;
            let id = cadence.id;
            let row = Frame::list_row(cx, format!("cadence-{id}"), selected)
                .h_auto()
                .px(px(10.0))
                .py(px(8.0))
                .flex_col()
                .items_start()
                .child(Words::of(cadence.name))
                .child(Frame::note(cx, Words::of(cadence.detail)));
            parts.push(if pending.is_none() {
                row.on_click(cx.listener(move |this, _, _, cx| {
                    this.app.system_ui().switch_to(id);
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
        let mut parts = vec![Self::heading(t!("Security report")).into_any_element()];
        let Some(checks) = report else {
            parts.push(
                Frame::note(cx, t!("This system has no security report.")).into_any_element(),
            );
            return Self::section(parts).into_any_element();
        };
        let failed = checks.iter().filter(|c| !c.passed).count();
        parts.push(
            div()
                .child(if failed == 0 {
                    t!("All %{count} checks passed.", count = checks.len())
                } else {
                    t!(
                        "%{failed} of %{count} checks did not pass.",
                        failed,
                        count = checks.len()
                    )
                })
                .into_any_element(),
        );
        // Failures first: they are what someone can act on.
        let mut sorted: Vec<&Check> = checks.iter().collect();
        sorted.sort_by_key(|c| c.passed);
        let t = Tokens::get(cx);
        for check in sorted {
            let (verdict, colour) = if check.passed {
                ("passed", t.primary)
            } else {
                (t!("did not pass"), t.destructive)
            };
            parts.push(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_color(colour)
                            .child(format!("{} · {verdict}", check.summary)),
                    )
                    .child(Frame::note(cx, check.description.clone()).w_full())
                    .into_any_element(),
            );
        }
        let reading = self.app.system_ui().reading();
        parts.push(
            div()
                .flex()
                .child(
                    Button::new(t!("Check again"))
                        .variant(ButtonVariant::Outline)
                        .enabled(!reading)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.system_ui().check_again();
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
        Self::section(parts).into_any_element()
    }

    fn machines(&mut self, cx: &mut Context<Self>) -> AnyElement {
        Self::section(vec![
            Self::heading(t!("Virtual machines")).into_any_element(),
            Self::line(Self::check(
                cx,
                "machines-show",
                t!("Show virtual machines"),
                self.app.settings.machines.show,
                |s, on| s.machines.show = on,
            ))
            .into_any_element(),
            Frame::note(
                cx,
                t!(
                    "Your apps are kept apart from each other and from the system whether you see \
                 this or not. On shows the Machines app and a dot in the top bar for each \
                 machine that is running, for making, starting and stopping them yourself."
                ),
            )
            .w_full()
            .into_any_element(),
        ])
        .into_any_element()
    }
}
