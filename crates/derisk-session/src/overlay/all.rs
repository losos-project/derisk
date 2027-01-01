//! All the windows the session's GPUI app draws over the desktop.

use derisk_gpui_shell::overlay::Start;
use mcsapi_compositor::{GpuiPictures, Remote};

use crate::Session;

impl Session {
    /// Their parts of the app, to start in the compositor.
    pub(crate) fn overlays(&mut self) -> Vec<Start> {
        vec![
            self.cards.link.app(Self::cards_reply),
            self.palette.link.app(Self::palette_reply),
            self.guide.link.app(Self::guide_reply),
            self.guide.hints.app(|_, ()| {}),
            self.osk.link.app(|_, ()| {}),
            self.board.link.app(Self::widgets_reply),
            self.stage.link.app(|_, ()| {}),
            self.sheet.link.app(Self::sheet_reply),
            self.cover.link.app(Self::cover_reply),
            self.caption.link.app(|_, ()| {}),
            self.osd.link().app(|_, ()| {}),
            self.dock.link().app(Self::dock_reply),
        ]
    }

    /// Lets their answers reach the session.
    pub(crate) fn attach_overlays(&mut self, remote: &Remote<Self>) {
        self.cards.link.attach(remote.clone());
        self.palette.link.attach(remote.clone());
        self.guide.link.attach(remote.clone());
        self.board.link.attach(remote.clone());
        self.sheet.link.attach(remote.clone());
        self.cover.link.attach(remote.clone());
        self.dock.link().attach(remote.clone());
    }

    /// Keeps what they drew, to paint it.
    pub(crate) fn keep_overlays(&mut self, pictures: &GpuiPictures) {
        self.sheet.link.keep(pictures);
        self.cover.link.keep(pictures);
        self.cards.link.keep(pictures);
        self.palette.link.keep(pictures);
        self.guide.link.keep(pictures);
        self.guide.hints.keep(pictures);
        self.osk.link.keep(pictures);
        self.board.link.keep(pictures);
        self.stage.link.keep(pictures);
        self.caption.link.keep(pictures);
        self.osd.link().keep(pictures);
        self.dock.link().keep(pictures);
    }
}
