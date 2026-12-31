//! What is in the menus, as the app sends it: lists of lines, each known by
//! a pair of numbers, that lead to one another.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use derisk_tray::Node;
use zbus::{OwnedVariant, Variant};

use crate::room::Room;

/// A list's numbers: the group it is sent with, and which one of it.
pub(super) type Id = (u32, u32);
/// A list as `Start` returns it.
pub(super) type Sent = (u32, u32, Vec<Line>);
/// A change of a list: from which line on how many go, and what comes there.
pub(super) type Added = (u32, u32, u32, u32, Vec<Line>);

/// One line: an entry, or a list that stands in its place.
pub(super) type Line = HashMap<String, OwnedVariant>;

/// The lists there are.
#[derive(Default)]
pub(super) struct Model {
    lists: BTreeMap<Id, Vec<Line>>,
    /// The groups that were asked for.
    groups: BTreeSet<u32>,
}

impl Model {
    /// The menu bar itself.
    pub(super) const BAR: Id = (0, 0);
    /// How many groups are asked for.
    const MOST: usize = 1024;

    /// The lines of a list.
    pub(super) fn lines(&self, list: Id) -> &[Line] {
        self.lists.get(&list).map_or(&[], Vec::as_slice)
    }

    /// The groups that lines lead to and that were not asked for yet.
    pub(super) fn missing(&self) -> Vec<u32> {
        let lines = self.lists.values().flatten();
        let inside = lines.flat_map(|line| [Self::section(line), Self::menu(line)]);
        let wanted = inside.flatten().chain([Self::BAR]).map(|(group, _)| group);
        let missing: BTreeSet<u32> = wanted
            .filter(|group| !self.groups.contains(group))
            .collect();
        let room = Self::MOST.saturating_sub(self.groups.len());
        missing.into_iter().take(room).collect()
    }

    /// Takes in the groups `asked` for.
    pub(super) fn take(&mut self, asked: &[u32], sent: Vec<Sent>) {
        self.groups.extend(asked);
        for (group, list, lines) in sent {
            if asked.contains(&group) {
                self.lists.insert((group, list), Self::fit(lines));
            }
        }
    }

    /// Takes in what changed.
    pub(super) fn change(&mut self, changes: Vec<Added>) {
        for (group, list, from, gone, lines) in changes {
            if !self.groups.contains(&group) {
                continue;
            }
            let had = self.lists.entry((group, list)).or_default();
            let place = |line: u32| usize::try_from(line).unwrap_or(usize::MAX).min(had.len());
            let (from, end) = (place(from), place(from.saturating_add(gone)));
            had.splice(from..end, Self::fit(lines));
            had.truncate(Room::MOST);
        }
    }

    fn fit(mut lines: Vec<Line>) -> Vec<Line> {
        lines.truncate(Room::MOST);
        lines
    }

    /// The names of the actions that fill in the menu `title` and those
    /// inside it, when they are told that it is open.
    pub(super) fn fills(&self, title: &str) -> Vec<String> {
        let mut names = Vec::new();
        let mut seen = BTreeSet::new();
        let mut lists = vec![Self::BAR];
        while let Some(list) = lists.pop() {
            for line in self.lines(list) {
                // In the bar's own lists only the one that opens counts.
                let other = names.is_empty() && Self::label(line) != title;
                let menu = Self::menu(line).filter(|_| !other);
                if menu.is_some() {
                    names.extend(Self::text(line, "submenu-action").map(str::to_owned));
                }
                let inside = [Self::section(line), menu].into_iter().flatten();
                lists.extend(inside.filter(|list| seen.insert(*list)));
            }
        }
        names
    }

    /// The text a line has for `name`.
    pub(super) fn text<'line>(line: &'line Line, name: &str) -> Option<&'line str> {
        match line.get(name).map(|value| &**value)? {
            Variant::Str(text) => Some(text.as_str()),
            _ => None,
        }
    }

    /// What a line is called.
    pub(super) fn label(line: &Line) -> String {
        Node::plain(Self::text(line, "label").unwrap_or_default())
    }

    /// The list that stands in a line's place.
    pub(super) fn section(line: &Line) -> Option<Id> {
        Self::link(line, ":section")
    }

    /// The list a line opens as a menu.
    pub(super) fn menu(line: &Line) -> Option<Id> {
        Self::link(line, ":submenu")
    }

    fn link(line: &Line, name: &str) -> Option<Id> {
        let Variant::Structure(list) = &**line.get(name)? else {
            return None;
        };
        match list.fields() {
            [Variant::U32(group), Variant::U32(list)] => Some((*group, *list)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(label: &str) -> Line {
        let label = OwnedVariant::try_from(Variant::new(label.to_owned())).unwrap();
        [("label".to_owned(), label)].into()
    }

    fn labels(model: &Model) -> Vec<String> {
        model.lines(Model::BAR).iter().map(Model::label).collect()
    }

    #[test]
    fn a_change_replaces_only_the_lines_it_names() {
        let mut model = Model::default();
        assert_eq!(model.missing(), [0]);
        let lines = ["_File", "Edit", "Help"].map(line).to_vec();
        model.take(&[0], vec![(0, 0, lines), (7, 0, vec![line("unasked")])]);
        assert_eq!(model.missing(), [0; 0]);
        assert_eq!(model.lines((7, 0)), []);

        model.change(vec![(0, 0, 1, 1, vec![line("View"), line("Go")])]);
        assert_eq!(labels(&model), ["File", "View", "Go", "Help"]);
        // Further than there are lines.
        model.change(vec![(0, 0, 3, u32::MAX, Vec::new())]);
        model.change(vec![(0, 0, 90, 5, vec![line("End")])]);
        assert_eq!(labels(&model), ["File", "View", "Go", "End"]);
        model.change(vec![(9, 0, 0, 0, vec![line("unasked")])]);
        assert_eq!(model.lines((9, 0)), []);
    }
}
