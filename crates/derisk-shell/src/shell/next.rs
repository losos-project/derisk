//! Where the next window will go.

use super::Shell;

impl Shell {
    /// The size the next window will have, for one that draws before it is
    /// shown. It is placed and taken away again, by the rules every window
    /// is placed by.
    pub fn size_of_next(&mut self) -> Option<(i32, i32)> {
        let id = self.insert_window("", "");
        let placed = self.placements().into_iter().find(|p| p.window == id);
        let _ = self.unmap_window(id);
        placed.map(|p| (p.client.size.w, p.client.size.h))
    }
}

#[cfg(test)]
mod tests {
    use mcsapi::Geometry;

    use super::*;

    #[test]
    fn asking_changes_nothing() {
        let mut shell = Shell::new(Geometry::new((0, 0).into(), (1920, 1080).into()), false);
        let first = shell.insert_window("a", "a");
        let alone = shell.placements();
        let half = shell.size_of_next().unwrap();
        assert_eq!(shell.placements(), alone);
        assert_eq!(shell.focused(), Some(first));
        let second = shell.insert_window("b", "b");
        let placed = shell.placements();
        let placed = placed.iter().find(|p| p.window == second).unwrap();
        assert_eq!((placed.client.size.w, placed.client.size.h), half);
        assert!(half.0 < alone[0].client.size.w);
    }
}
