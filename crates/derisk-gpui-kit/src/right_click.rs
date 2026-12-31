//! The menu of a right click.

use gpui::{
    AnyElement, App, Context, DismissEvent, Div, Entity, FocusHandle, Focusable as _,
    InteractiveElement as _, IntoElement, MenuItem, MouseButton, MouseDownEvent, ParentElement,
    Pixels, Point, Subscription, Window, anchored, deferred, px,
};
use mcsapi_components_gpui::ui::ContextMenu;

/// The menu of a window's last right click, while it is open.
#[derive(Default)]
pub struct RightClick {
    open: Option<Open>,
}

struct Open {
    menu: Entity<ContextMenu>,
    position: Point<Pixels>,
    _dismissed: Subscription,
}

/// A view whose right clicks open a menu.
pub trait RightClicked: Sized + 'static {
    /// The menu, where the view keeps it.
    fn right_click(&mut self) -> &mut RightClick;

    /// What a right click offers now. Without items there is no menu.
    fn right_click_items(&mut self, _: &App) -> Vec<MenuItem> {
        Vec::new()
    }
}

impl RightClick {
    /// Opens the menu with `items` at `position`. They do what they do for
    /// `home`, which has the keyboard again once the menu is gone.
    pub fn open<V: RightClicked>(
        home: FocusHandle,
        items: Vec<MenuItem>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> Self {
        let context = home.clone();
        let menu = ContextMenu::build(window, cx, |menu, _, _| {
            items
                .into_iter()
                .fold(menu.context(context), Self::with_item)
        });
        window.focus(&menu.focus_handle(cx), cx);
        let dismissed = cx.subscribe_in(
            &menu,
            window,
            move |view, _, _: &DismissEvent, window, cx| {
                view.right_click().open = None;
                if window.focused(cx).is_none() {
                    window.focus(&home, cx);
                }
                cx.notify();
            },
        );
        cx.notify();
        Self {
            open: Some(Open {
                menu,
                position,
                _dismissed: dismissed,
            }),
        }
    }

    /// Has a right click anywhere on `content` open the view's menu.
    /// What is under the pointer can say so first, in a listener of its own.
    pub fn on<V: RightClicked>(content: Div, home: &FocusHandle, cx: &mut Context<V>) -> Div {
        let home = home.clone();
        let open = move |view: &mut V,
                         click: &MouseDownEvent,
                         window: &mut Window,
                         cx: &mut Context<V>| {
            let items = view.right_click_items(cx);
            if !items.is_empty() {
                let menu = Self::open(home.clone(), items, click.position, window, cx);
                *view.right_click() = menu;
            }
        };
        content.on_mouse_down(MouseButton::Right, cx.listener(open))
    }

    fn with_item(menu: ContextMenu, item: MenuItem) -> ContextMenu {
        match item {
            MenuItem::Action {
                name,
                action,
                checked,
                disabled,
                ..
            } => menu.action_checked_with_disabled(name, action, checked, disabled),
            _ => menu.separator(),
        }
    }

    /// The open menu, to draw over everything else.
    #[must_use]
    pub fn menu(&self) -> Option<AnyElement> {
        let open = self.open.as_ref()?;
        let menu = anchored()
            .position(open.position)
            .snap_to_window_with_margin(px(8.0))
            .child(open.menu.clone());
        Some(deferred(menu).with_priority(1).into_any_element())
    }
}
