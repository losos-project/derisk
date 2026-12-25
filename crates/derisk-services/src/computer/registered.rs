//! The accessibility trees programs register for their own windows, checked
//! before the compositor takes them.

use derisk_ipc::ipc::TreeNode;
use mcsapi::WindowId;
use mcsapi_compositor::{
    a11y::{Origin, Subtree},
    accesskit::{self, Node, NodeId, Toggled},
};

use super::{element_action, role::parse_role};

/// Most nodes one window may register, so a runaway program cannot make
/// every tree build slow.
const MAX_REGISTERED_NODES: usize = 4096;

/// Registered node IDs must stay below this; the shell's own nodes for a
/// window (its title-bar buttons) use the IDs above.
const REGISTERED_ID_LIMIT: u64 = 1 << 62;

/// Longest name or value kept from a registered node.
const MAX_TEXT: usize = 4096;

fn truncated(text: &str) -> String {
    text.chars().take(MAX_TEXT).collect()
}

/// A registered tree as compositor nodes, after checking it.
///
/// # Errors
/// When there are too many nodes, or an ID is taken twice or too large.
pub fn subtree(window: WindowId, nodes: &[TreeNode]) -> Result<Subtree, String> {
    if nodes.len() > MAX_REGISTERED_NODES {
        return Err(format!("at most {MAX_REGISTERED_NODES} nodes per window"));
    }
    let ids: std::collections::HashSet<u64> = nodes.iter().map(|n| n.id).collect();
    if ids.len() != nodes.len() {
        return Err("node IDs must be unique".into());
    }
    if let Some(n) = nodes.iter().find(|n| n.id >= REGISTERED_ID_LIMIT) {
        return Err(format!("node ID {} is not below 2^62", n.id));
    }
    let children: std::collections::HashSet<u64> = nodes
        .iter()
        .flat_map(|n| n.children.iter().copied())
        .collect();
    let converted = nodes
        .iter()
        .map(|n| {
            let mut node = Node::new(parse_role(&n.role));
            if !n.name.is_empty() {
                node.set_label(truncated(&n.name));
            }
            if let Some(value) = &n.value {
                node.set_value(truncated(value));
            }
            if let Some(b) = n.bounds {
                node.set_bounds(accesskit::Rect {
                    x0: f64::from(b.x),
                    y0: f64::from(b.y),
                    x1: f64::from(b.x + b.w),
                    y1: f64::from(b.y + b.h),
                });
            }
            node.set_children(
                n.children
                    .iter()
                    .filter(|c| ids.contains(c))
                    .map(|c| NodeId(*c))
                    .collect::<Vec<_>>(),
            );
            for action in &n.actions {
                node.add_action(element_action(*action));
            }
            if let Some(t) = n.toggled {
                node.set_toggled(if t { Toggled::True } else { Toggled::False });
            }
            if n.disabled {
                node.set_disabled();
            }
            (NodeId(n.id), node)
        })
        .collect();
    Ok(Subtree {
        window,
        roots: nodes
            .iter()
            .filter(|n| !children.contains(&n.id))
            .map(|n| NodeId(n.id))
            .collect(),
        nodes: converted,
        origin: Origin::App,
    })
}

#[cfg(test)]
mod tests {
    use derisk_ipc::ipc::ElementAction;

    use super::*;

    #[test]
    fn registered_trees_are_checked() {
        let w = WindowId::new(1).unwrap();
        let node = |id, children: Vec<u64>| TreeNode {
            id,
            role: "button".into(),
            name: "Play".into(),
            value: None,
            bounds: None,
            children,
            actions: vec![ElementAction::Click],
            focused: false,
            toggled: None,
            disabled: false,
        };
        let tree = subtree(w, &[node(1, vec![2, 99]), node(2, vec![])]).unwrap();
        assert_eq!(tree.roots, [NodeId(1)]);
        assert_eq!(
            tree.nodes[0].1.children(),
            [NodeId(2)],
            "unknown children dropped"
        );
        assert!(subtree(w, &[node(1, vec![]), node(1, vec![])]).is_err());
        assert!(subtree(w, &[node(REGISTERED_ID_LIMIT, vec![])]).is_err());
    }
}
