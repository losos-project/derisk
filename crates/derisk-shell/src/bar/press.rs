//! What the shell does for a click on the GPUI bar.

use derisk_bar::{Drag, Press};

use crate::shell::Shell;
use derisk_actions::{action::Action, keys::SETTINGS};

impl Shell {
    /// Carries out the part of `press` that is not an [`Action`] (dragging
    /// the title moves a window) and returns the actions it stands for.
    pub fn press(&mut self, press: Press) -> Vec<Action> {
        let action = match press {
            Press::Overview => Action::Overview { visible: None },
            Press::Search => Action::Palette { visible: None },
            Press::Failed | Press::Agent => Action::Palette {
                visible: Some(true),
            },
            Press::Keyboard => Action::Keyboard { visible: None },
            Press::Close { window: id } => Action::Close { window: Some(id) },
            Press::Minimize { window: id } => Action::Minimize { window: Some(id) },
            Press::Maximize { window: id } => Action::ToggleMaximize { window: Some(id) },
            Press::Focus { window } => Action::Focus { window },
            Press::Calendars => Action::LaunchAction {
                app: SETTINGS.to_owned(),
                id: "calendars".to_owned(),
            },
            Press::Machines => Action::Launch {
                app: derisk_machines::APP_ID.to_owned(),
            },
            Press::Indicator { id } => {
                let page = self.indicators.get(&id).and_then(|told| told.opens.clone());
                let Some(page) = page else {
                    return Vec::new();
                };
                Action::LaunchAction {
                    app: page.app,
                    id: page.action,
                }
            }
            Press::Tray { id, item } => Action::ActivateTray { id, item },
            Press::Menu { window, item } => Action::ActivateMenu {
                window: Some(window),
                item,
            },
            Press::Title { drag, x, y } => {
                match drag {
                    Drag::Start => self.grab_title((x, y)),
                    Drag::Move => {
                        self.pointer_motion((x, y));
                    }
                    Drag::End => {
                        self.pointer_up();
                    }
                }
                return Vec::new();
            }
        };
        vec![action]
    }
}
