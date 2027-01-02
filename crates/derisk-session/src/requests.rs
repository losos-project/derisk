//! What windows ask of the shell.

use derisk_actions::action::Action;
use derisk_app_menus::Order;
use derisk_bar::{Menu, MenuEntry, MenuMark};
use mcsapi::WindowId;
use mcsapi_compositor::{ClientRequest, TextField, WindowHint, global_menu as sent};
use tracing::warn;

use super::session::Session;

impl Session {
    pub(super) fn client_request(&mut self, window: WindowId, request: ClientRequest) {
        if self.lock.is_locked() {
            return;
        }
        let action = match request {
            ClientRequest::Maximize => self.shell.maximize_asked(window),
            ClientRequest::Fullscreen(on) => self.shell.fullscreen_asked(window, on),
            ClientRequest::Minimize => Some(Action::Minimize {
                window: Some(window.get()),
            }),
            // Requests added to the compositor later are ignored until handled.
            _ => None,
        };
        if let Some(action) = action {
            self.dispatch(vec![action]);
        }
    }

    /// Dialogs float centred on the window they belong to, and a modal one
    /// keeps its parent's input until it closes.
    pub(super) fn window_hint(&mut self, window: WindowId, hint: &WindowHint) {
        let result = match hint {
            WindowHint::Parent(parent) => self.shell.set_parent(window, *parent),
            WindowHint::Modal(modal) => self.shell.set_modal(window, *modal),
            WindowHint::Menus(menus) => {
                let menus = menus.iter().map(Self::sent_menu).collect();
                self.shell.menus.register_app(window.get(), menus);
                Ok(())
            }
            WindowHint::BusMenu(menu) => {
                self.tell_app_menus(Order::Named {
                    window: window.get(),
                    menu: menu.clone(),
                });
                Ok(())
            }
            WindowHint::Size(size) => self.shell.fit_floating(window, *size),
            _ => Ok(()),
        };
        if let Err(e) = result {
            warn!("window {window}: {e}");
        }
    }

    /// A menu an app sent, as the top bar shows it.
    fn sent_menu(menu: &sent::Menu) -> Menu {
        Menu {
            title: menu.label.clone(),
            entries: menu.entries.iter().map(Self::sent_entry).collect(),
        }
    }

    fn sent_entry(entry: &sent::Entry) -> MenuEntry {
        match entry {
            sent::Entry::Separator => MenuEntry::Separator,
            sent::Entry::Menu(menu) => {
                let Menu { title, entries } = Self::sent_menu(menu);
                MenuEntry::Submenu {
                    label: title,
                    entries,
                }
            }
            sent::Entry::Item(item) => MenuEntry::Item {
                id: item.id.clone(),
                label: item.label.clone(),
                shortcut: item.shortcut.clone(),
                enabled: !item.disabled,
                mark: item.mark.map(|mark| match mark {
                    sent::Mark::Switch(on) => MenuMark::Switch(on),
                    sent::Mark::Choice(on) => MenuMark::Choice(on),
                }),
            },
        }
    }

    /// The bell asks for attention on a window the person is not looking
    /// at; in the one they are, they already heard it, or see its cause.
    pub(super) fn bell(&mut self, window: Option<WindowId>) {
        if let Some(window) = window {
            let _ = self.shell.set_attention(window, true);
        }
    }

    /// A window asked to come forward with a token from something the
    /// person did. It does, unless the screen is locked or a dialog of the
    /// shell's own has the keyboard (the palette, polkit's prompt), where
    /// taking it away would lose what is being typed: it asks for
    /// attention instead.
    ///
    /// A window from an untrusted machine always only asks. The token
    /// proves that something in that machine was clicked, and the machine
    /// can click itself: a window that could bring itself forward could
    /// cover the one being typed into and take what is typed next. The
    /// person brings it forward themselves, from the top bar or the palette.
    pub(super) fn activate(&mut self, window: WindowId) {
        let busy = self.lock.is_locked()
            || self.locked_elsewhere
            || self.shell.palette_visible()
            || !self.polkit.is_empty()
            || self.shell.is_untrusted(window);
        if busy {
            let _ = self.shell.set_attention(window, true);
        } else {
            self.dispatch(vec![Action::Focus {
                window: window.get(),
            }]);
        }
    }

    /// A GTK or Qt app's text field took or lost focus. On a touchscreen the
    /// keyboard comes up for it; with a pointer the
    /// hardware keyboard is the one in use, so it only stops learning words
    /// typed into password fields.
    pub(super) fn text_input(&mut self, field: Option<TextField>) {
        self.osk.learns(!field.is_some_and(|f| f.password));
        if !self.shell.profile().touch {
            return;
        }
        let show = match field {
            Some(_) if !self.shell.keyboard_visible() => {
                self.osk.for_field = true;
                true
            }
            None if self.osk.for_field => {
                self.osk.for_field = false;
                false
            }
            _ => return,
        };
        self.dispatch(vec![Action::Keyboard {
            visible: Some(show),
        }]);
    }
}
