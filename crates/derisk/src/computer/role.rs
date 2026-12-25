//! The names agents use for accessibility roles.

use mcsapi_compositor::accesskit::Role;

/// Roles agents and registering programs can name.
const ROLES: &[Role] = &[
    Role::Button,
    Role::CheckBox,
    Role::RadioButton,
    Role::Switch,
    Role::TextInput,
    Role::MultilineTextInput,
    Role::SearchInput,
    Role::PasswordInput,
    Role::Label,
    Role::Paragraph,
    Role::Heading,
    Role::Link,
    Role::Image,
    Role::List,
    Role::ListItem,
    Role::ListBox,
    Role::ListBoxOption,
    Role::Menu,
    Role::MenuBar,
    Role::MenuItem,
    Role::MenuItemCheckBox,
    Role::ComboBox,
    Role::Tab,
    Role::TabList,
    Role::TabPanel,
    Role::Slider,
    Role::SpinButton,
    Role::ProgressIndicator,
    Role::ScrollBar,
    Role::ScrollView,
    Role::Toolbar,
    Role::Dialog,
    Role::AlertDialog,
    Role::Alert,
    Role::Tooltip,
    Role::Table,
    Role::Row,
    Role::Cell,
    Role::Tree,
    Role::TreeItem,
    Role::Group,
    Role::Pane,
    Role::Window,
    Role::Document,
    Role::GenericContainer,
    Role::Unknown,
];

/// `CheckBox` → `check_box`.
pub(super) fn role_name(role: Role) -> String {
    let mut name = String::new();
    for (i, c) in format!("{role:?}").chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                name.push('_');
            }
            name.push(c.to_ascii_lowercase());
        } else {
            name.push(c);
        }
    }
    name
}

/// The role named `name`, or a plain container.
pub(super) fn parse_role(name: &str) -> Role {
    let name = name.trim().to_ascii_lowercase();
    ROLES
        .iter()
        .copied()
        .find(|r| role_name(*r) == name)
        .unwrap_or(Role::GenericContainer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_round_trip_through_their_names() {
        for role in ROLES {
            assert_eq!(parse_role(&role_name(*role)), *role, "{role:?}");
        }
        assert_eq!(role_name(Role::CheckBox), "check_box");
        assert_eq!(parse_role("no_such_role"), Role::GenericContainer);
    }
}
