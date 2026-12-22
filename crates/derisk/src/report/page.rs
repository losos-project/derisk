//! A report drawn as a page of the dialog.

use derisk_report::{Report, Reporting};
use egui::{RichText, Ui};
use mcsapi::toolkit::egui;
use mcsapi_components::{Alert, AlertVariant, Spinner, Tokens};

/// Draws a [`Report`] as a page.
pub trait ShowReport {
    /// Draws the page for where the report is.
    fn show(&mut self, ui: &mut Ui);

    /// Draws `code` as squares, dark on light whatever the theme, since that
    /// is what cameras read.
    fn qr(ui: &mut Ui, code: &qrcode::QrCode) {
        let width = code.width();
        let quiet = 4;
        let side = (width + 2 * quiet) as f32;
        let size = 200.0_f32.min(ui.available_width());
        let module = size / side;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, 0, egui::Color32::WHITE);
        for (i, color) in code.to_colors().iter().enumerate() {
            if *color == qrcode::Color::Dark {
                let (x, y) = ((i % width + quiet) as f32, (i / width + quiet) as f32);
                let min = rect.min + egui::vec2(x * module, y * module);
                let square = egui::Rect::from_min_size(min, egui::vec2(module, module));
                painter.rect_filled(square, 0, egui::Color32::BLACK);
            }
        }
    }

    /// A spinner with a line beside it, for work in progress.
    fn busy(ui: &mut Ui, text: &str) {
        ui.horizontal(|ui| {
            ui.add(Spinner::new().size(18.0));
            ui.add_space(6.0);
            ui.label(text);
        });
    }

    /// An error, or a note, under the controls.
    fn notice(ui: &mut Ui, text: &str, error: bool) {
        if error {
            ui.add(Alert::new(text).variant(AlertVariant::Destructive));
        } else {
            let tokens = Tokens::current(ui.ctx());
            ui.label(
                RichText::new(text)
                    .font(tokens.body_font())
                    .color(tokens.muted_foreground),
            );
        }
    }
}

impl ShowReport for Report {
    fn show(&mut self, ui: &mut Ui) {
        let tokens = Tokens::current(ui.ctx());
        match &self.state {
            Reporting::Writing => {
                Self::busy(ui, "Writing the report…");
                return;
            }
            Reporting::Starting => {
                Self::busy(ui, "Asking GitHub for a sign-in code…");
                return;
            }
            Reporting::SignIn { uri, code, qr } => {
                ui.label(
                    RichText::new(format!(
                        "On a phone or another computer, open {uri} and enter this code:"
                    ))
                    .font(tokens.body_font()),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(code)
                        .font(egui::FontId::monospace(32.0))
                        .strong(),
                );
                ui.add_space(8.0);
                if let Some(qr) = qr {
                    Self::qr(ui, qr);
                    ui.add_space(8.0);
                }
                Self::busy(ui, "The report is sent as soon as you approve it there.");
                return;
            }
            Reporting::Sent { url, existing, qr } => {
                let said = if *existing {
                    "Someone already reported this problem, so the report was added to theirs."
                } else {
                    "Reported. Thank you: the developers can see what went wrong."
                };
                ui.label(RichText::new(said).font(tokens.body_font()).strong());
                ui.add_space(8.0);
                ui.label(RichText::new(url).monospace());
                ui.add_space(8.0);
                if let Some(qr) = qr {
                    Self::qr(ui, qr);
                }
                return;
            }
            Reporting::Failed(message) => {
                Self::notice(ui, message, true);
                ui.add_space(8.0);
            }
            Reporting::Ready => {}
        }
        let Some((repository, title, body)) = &self.written else {
            return;
        };
        Self::notice(
            ui,
            &format!(
                "This opens an issue in {repository} on GitHub with the text below. It is public, so MAC and IP addresses are left out. Nothing is sent until you sign in to GitHub and approve it."
            ),
            false,
        );
        ui.add_space(8.0);
        ui.label(
            RichText::new("What were you doing? (optional)")
                .font(tokens.small_font())
                .strong()
                .color(tokens.foreground),
        );
        ui.add_space(2.0);
        ui.add(
            egui::TextEdit::multiline(&mut self.note)
                .desired_rows(2)
                .desired_width(f32::INFINITY),
        );
        ui.add_space(10.0);
        egui::ScrollArea::vertical()
            .id_salt("report-text")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.label(RichText::new(title).strong());
                ui.add_space(4.0);
                ui.label(
                    RichText::new(body)
                        .monospace()
                        .size(12.0)
                        .color(tokens.muted_foreground),
                );
            });
    }
}
