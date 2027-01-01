//! The touchscreen of whoever looks at the page.

use js_sys::{Function, Reflect, wasm_bindgen::JsCast as _};

use super::{Node, Tree, insert};

/// The page's visitor.
pub(super) struct Visitor;

impl Visitor {
    /// Lists a touchscreen as the kernel does, if the browser has one.
    pub(super) fn seed(tree: &mut Tree) {
        if Self::coarse_pointer() {
            let device = |file: &str| format!("/sys/class/input/input0/{file}");
            insert(tree, &device("properties"), Node::file("2\n", 0o444));
            let fingers = Node::file("20000000000000\n", 0o444);
            insert(tree, &device("capabilities/abs"), fingers);
        }
    }

    /// What `matchMedia` answers about a finger.
    fn coarse_pointer() -> bool {
        let page = js_sys::global();
        let ask = Reflect::get(&page, &"matchMedia".into()).ok();
        let ask = ask.and_then(|ask| ask.dyn_into::<Function>().ok());
        let answer = ask.and_then(|ask| ask.call1(&page, &"(any-pointer: coarse)".into()).ok());
        let matches = answer.and_then(|answer| Reflect::get(&answer, &"matches".into()).ok());
        matches.is_some_and(|matches| matches.is_truthy())
    }
}
