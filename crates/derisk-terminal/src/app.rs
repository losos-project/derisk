//! The window: winit's event loop, feeding the emulator and asking for
//! frames.

mod act;
mod buttons;
mod events;
mod keys;
mod menus;
mod pointer;
mod screen;
mod shell;
mod window;

use std::{cell::RefCell, fs::File, rc::Rc, time::Instant};

use alacritty_terminal::{
    event::{Event, EventListener},
    index::Point,
    term::{Config, Term, color::COUNT, test::TermSize},
    vte::ansi::{Processor, Rgb, StdSyncHandler},
};
use crossbeam_channel::{Receiver, Sender, TrySendError};
use derisk_nearest::Nearest;
use derisk_terminal_clipboard::Clipboard;
use winit::{dpi::PhysicalPosition, keyboard::ModifiersState, window::Window};

use crate::{
    Renderer as Choice,
    atlas::Glyphs,
    cpu,
    frame::{Frame, Layout},
    gpu,
    input::Button,
    theme,
};

/// What the pty threads tell the event loop.
#[derive(Debug)]
pub enum Wake {
    /// The shell printed something; it is waiting in the channel.
    Output,
    /// The shell is gone.
    Exited,
    /// The person picked this item of the menus.
    Picked(String),
}

/// The emulator's events, queued while it parses and handled after.
#[derive(Clone, Default)]
struct Listener(Rc<RefCell<Vec<Event>>>);

impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        self.0.borrow_mut().push(event);
    }
}

enum Renderer {
    // Boxed: its GL function table is kilobytes, the software one a pointer.
    Gpu(Box<gpu::Renderer>),
    Cpu(cpu::Renderer),
}

/// What the event loop holds.
pub struct App<'a> {
    renderer: Option<Renderer>,
    clipboard: Option<Clipboard>,
    window: Option<Rc<Window>>,
    choice: Choice,
    name: crate::Name,
    pty: &'a File,
    output: Receiver<Vec<u8>>,
    input: Sender<Vec<u8>>,
    term: Term<Listener>,
    events: Listener,
    parser: Processor<StdSyncHandler>,
    glyphs: Glyphs,
    look: theme::Look,
    palette: [Rgb; COUNT],
    watch: theme::Watch,
    frame: Frame,
    layout: Layout,
    modifiers: ModifiersState,
    focused: bool,
    /// Ctrl+plus and Ctrl+minus, as a factor of the theme's size.
    zoom: f32,
    scale: f64,
    pointer: PhysicalPosition<f64>,
    /// The mouse button held down, for selections and drag reports.
    held: Option<Button>,
    /// The last left click, for double and triple clicks.
    last_click: Option<(Instant, Point, u8)>,
    /// Wheel movement smaller than a line, kept for the next event.
    scrolled: f64,
    /// `None` where the desktop shows no menus.
    menus: Option<menus::Menus>,
}

impl<'a> App<'a> {
    #[must_use]
    pub fn new(
        choice: Choice,
        name: crate::Name,
        pty: &'a File,
        output: Receiver<Vec<u8>>,
        input: Sender<Vec<u8>>,
        glyphs: Glyphs,
        // The theme the watch read first, and the watch.
        (look, watch): (theme::Look, theme::Watch),
    ) -> Self {
        let events = Listener::default();
        let term = Term::new(Config::default(), &TermSize::new(80, 24), events.clone());
        let palette = look.palette();
        Self {
            renderer: None,
            clipboard: None,
            window: None,
            choice,
            name,
            pty,
            output,
            input,
            term,
            events,
            parser: Processor::new(),
            glyphs,
            look,
            palette,
            watch,
            frame: Frame::default(),
            layout: Layout {
                width: 0,
                height: 0,
                padding: 0,
                columns: 80,
                lines: 24,
            },
            modifiers: ModifiersState::empty(),
            focused: true,
            zoom: 1.0,
            scale: 1.0,
            pointer: PhysicalPosition::new(0.0, 0.0),
            held: None,
            last_click: None,
            scrolled: 0.0,
            menus: None,
        }
    }

    fn send(&self, bytes: Vec<u8>) {
        if bytes.is_empty() {
            return;
        }
        // The writer is a channel away; when the shell has stopped reading
        // and its queue is full, what is typed now is dropped rather than
        // freezing the window until it reads again.
        if let Err(TrySendError::Full(_)) = self.input.try_send(bytes) {
            tracing::warn!("the shell is not reading its input; dropped a key");
        }
    }

    fn redraw(&self) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    /// The font size in physical pixels.
    fn font_size(&self) -> f32 {
        let scale: f32 = self.scale.nearest();
        self.look.size * self.zoom * scale
    }
}
