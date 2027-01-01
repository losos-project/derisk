//! The Machines app as a GPUI view.
//!
//! The machines, the new-machine form and the orders to the keeper and `losos-machine` come
//! from `derisk-machines`; this draws them in the shared frame.

mod confirm;
mod form;
mod menus;
mod page;
mod render;
mod services;
mod view;

use derisk_gpui_kit::{RightClick, Sidebar, glyph::Glyphs, menus::Menus};
use derisk_machines::MachinesModel;
use derisk_words::t;
use gpui::{AppContext as _, Context, Entity, FocusHandle, Subscription, Window};
use mcsapi_components_gpui::TextInput;

pub(crate) use menus::Ask;
pub(crate) use view::MachineView;

/// The Machines window's root view.
pub struct Machines {
    model: MachinesModel,
    glyphs: Glyphs,
    name: Entity<TextInput>,
    memory: Entity<TextInput>,
    cpus: Entity<TextInput>,
    disk: Entity<TextInput>,
    /// The keyboard, while it is in no field.
    focus: FocusHandle,
    right_click: RightClick,
    sidebar: Sidebar,
    _subscriptions: Vec<Subscription>,
}

impl Machines {
    /// The Machines app, watching the machines.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = |cx: &mut Context<Self>| cx.new(TextInput::new);
        let (name, memory, cpus, disk) = (field(cx), field(cx), field(cx), field(cx));
        Self::bind_keys(cx);
        let focus = cx.focus_handle();
        let sidebar = Sidebar::new(&focus, cx);
        let subscriptions = vec![
            Menus::keep_keyboard(focus.clone(), window, cx),
            cx.observe(&name, |this: &mut Self, input, cx| {
                let text = input.read(cx).text().to_owned();
                this.edit(|form| form.name = text);
                cx.notify();
            }),
            cx.observe(&memory, |this: &mut Self, input, cx| {
                let value = input.read(cx).text().trim().parse().unwrap_or(0);
                this.edit(|form| form.memory_mib = value);
                cx.notify();
            }),
            cx.observe(&cpus, |this: &mut Self, input, cx| {
                let value = input.read(cx).text().trim().parse().unwrap_or(0);
                this.edit(|form| form.cpus = value);
                cx.notify();
            }),
            cx.observe(&disk, |this: &mut Self, input, cx| {
                let value = input.read(cx).text().trim().parse().unwrap_or(0);
                this.edit(|form| form.disk_gib = value);
                cx.notify();
            }),
        ];
        window.set_window_title(t!("Machines"));
        cx.spawn(async move |this, cx| {
            loop {
                let wait = this.update(cx, |this, cx| {
                    this.model.receive();
                    this.model.look_if_stale();
                    cx.notify();
                    this.model.refresh_after()
                });
                let Ok(wait) = wait else { break };
                cx.background_executor().timer(wait).await;
            }
        })
        .detach();
        Self {
            model: MachinesModel::new(),
            glyphs: Glyphs::default(),
            name,
            memory,
            cpus,
            disk,
            focus,
            right_click: RightClick::default(),
            sidebar,
            _subscriptions: subscriptions,
        }
    }

    /// Changes the open form's fields.
    fn edit(&mut self, change: impl FnOnce(&mut derisk_machines::NewMachine)) {
        if let Some(form) = &mut self.model.form {
            change(form);
        }
    }
}

impl MachineView for Machines {
    fn model(&self) -> &MachinesModel {
        &self.model
    }

    fn model_mut(&mut self) -> &mut MachinesModel {
        &mut self.model
    }

    fn machines_sidebar(&self) -> &Sidebar {
        &self.sidebar
    }
}
