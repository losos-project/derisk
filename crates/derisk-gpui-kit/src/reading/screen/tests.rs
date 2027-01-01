//! What is pressed and typed on a screen nobody sees.

use gpui::{
    AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement, Render, Styled as _, Window, div, px,
};
use mcsapi_components_gpui::{Input, TextInput};

use super::Screen;
use crate::frame::Frame;

struct Form {
    around: FocusHandle,
    name: Entity<TextInput>,
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = self.name.read(cx).text().to_owned();
        // What is around the field takes a click beside it.
        let form = Frame::root(cx).track_focus(&self.around);
        let form = form.child(Input::new(&self.name));
        form.child(format!("Hello {name}"))
    }
}

#[test]
fn what_is_pressed_gets_what_is_typed() {
    let form = |_: &mut Window, cx: &mut gpui::App| {
        cx.new(|cx| Form {
            around: cx.focus_handle(),
            name: cx.new(|cx| TextInput::new(cx).placeholder("Name")),
        })
    };
    let mut screen = Screen::open(500.0, form).unwrap();
    assert!(!screen.press("Nothing").unwrap());
    assert!(screen.press("Name").unwrap());
    screen.write("Ann").unwrap();
    assert_eq!(screen.lines().unwrap(), ["Ann", "Hello Ann"]);
}

struct Path;

impl Render for Path {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(100.0)).child("/home/somebody/settings/file")
    }
}

#[test]
fn a_wrapped_path_is_read_as_one() {
    let mut screen = Screen::open(500.0, |_, cx| cx.new(|_| Path)).unwrap();
    assert_eq!(screen.lines().unwrap(), ["/home/somebody/settings/file"]);
}
