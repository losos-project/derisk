//! The shell's side: parsing what it prints, and doing what the emulator
//! asks for in return, such as a title, the clipboard or a reply.

use alacritty_terminal::{
    event::{Event, WindowSize},
    term::ClipboardType,
};
use winit::window::UserAttentionType;

use super::App;

/// Bytes of output parsed before a frame is let through. A shell printing
/// without pause would otherwise keep the parser busy and the window frozen.
const BUDGET: usize = 4 << 20;

impl App<'_> {
    /// Parses what the shell printed, up to the budget.
    pub(super) fn take_output(&mut self) {
        let mut parsed = 0;
        while parsed < BUDGET {
            let Ok(bytes) = self.output.try_recv() else {
                break;
            };
            self.parser.advance(&mut self.term, &bytes);
            parsed += bytes.len();
        }
        if parsed > 0 {
            self.handle_events();
            // Inside a synchronised update (the program asked, with mode
            // 2026, for its frame to appear whole) the parser holds the
            // bytes back; the frame comes when the update ends or times out.
            if self.parser.sync_timeout().sync_timeout().is_none() {
                self.redraw();
            }
        }
    }

    pub(super) fn handle_events(&mut self) {
        let events = std::mem::take(&mut *self.events.0.borrow_mut());
        for event in events {
            match event {
                Event::Title(title) => {
                    if let Some(window) = &self.window {
                        window.set_title(&title);
                    }
                }
                Event::ResetTitle => {
                    if let Some(window) = &self.window {
                        window.set_title(&self.name.title);
                    }
                }
                Event::PtyWrite(text) => self.send(text.into_bytes()),
                Event::ClipboardStore(kind, text) => {
                    if let Some(clipboard) = &self.clipboard {
                        match kind {
                            ClipboardType::Clipboard => clipboard.store(text),
                            ClipboardType::Selection => clipboard.store_primary(text),
                        }
                    }
                }
                Event::ClipboardLoad(kind, format) => {
                    let text = self.clipboard.as_ref().and_then(|c| match kind {
                        ClipboardType::Clipboard => c.load().ok(),
                        ClipboardType::Selection => c.load_primary().ok(),
                    });
                    self.send(format(&text.unwrap_or_default()).into_bytes());
                }
                Event::ColorRequest(index, format) => {
                    let color = self.term.colors()[index].unwrap_or(self.palette[index]);
                    self.send(format(color).into_bytes());
                }
                Event::TextAreaSizeRequest(format) => {
                    let cell = self.glyphs.fonts.cell();
                    self.send(
                        format(WindowSize {
                            num_lines: self.layout.lines as u16,
                            num_cols: self.layout.columns as u16,
                            cell_width: cell.width as u16,
                            cell_height: cell.height as u16,
                        })
                        .into_bytes(),
                    );
                }
                Event::Bell => {
                    if let Some(window) = &self.window
                        && !self.focused
                    {
                        window.request_user_attention(Some(UserAttentionType::Informational));
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::{
        grid::Dimensions,
        term::{Config, Term, test::TermSize},
    };

    use super::super::Listener;

    #[test]
    fn dimensions_follow_resizes() {
        let mut term = Term::new(
            Config::default(),
            &TermSize::new(80, 24),
            Listener::default(),
        );
        term.resize(TermSize::new(100, 30));
        assert_eq!((term.columns(), term.screen_lines()), (100, 30));
    }
}
