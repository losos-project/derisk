//! Shortcuts as the settings file's lines, and the defaults that changed
//! since a file was written.

use super::{Keys, Shortcut, Shortcuts};

/// Which defaults a settings file's shortcut lines were written against,
/// as `shortcut.edition = N`. The Settings app writes every shortcut when it
/// saves, defaults included, so a default that changes would otherwise never
/// reach anyone who has saved once. Files from before the line are edition 1.
pub const EDITION: u8 = 2;

/// Defaults that an edition replaced: a file older than the edition that
/// holds exactly the old keys gets the new default instead, since they were
/// never chosen, only saved.
const RETIRED: [(u8, Shortcut, &str); 2] = [
    // Super+Enter went to the terminal, as tiling desktops bind it, and the
    // main-pane swap moved up a Shift.
    (2, Shortcut::Promote, "Super+Enter"),
    (2, Shortcut::Terminal, "Ctrl+Alt+T"),
];

impl Shortcuts {
    /// Reads the file's shortcut lines as `edition`'s, until a
    /// `shortcut.edition` line says otherwise; [`Self::upgrade`] then brings
    /// them up to [`EDITION`].
    pub(crate) fn read_as(&mut self, edition: u8) {
        self.edition = edition;
    }

    /// Replaces the defaults retired since the file's edition, where the
    /// file still holds them, and marks it current.
    pub(crate) fn upgrade(&mut self) {
        for (since, shortcut, old) in RETIRED {
            if self.edition < since && self.get(shortcut) == Keys::parse(old) {
                self.set(shortcut, Some(shortcut.default_keys()));
            }
        }
        self.edition = EDITION;
    }

    /// Sets `shortcut.<id>` from its text: keys or `none`.
    pub(crate) fn set_text(&mut self, id: &str, value: &str) -> bool {
        if id == "edition" {
            return value
                .parse()
                .ok()
                .filter(|e| (1..=EDITION).contains(e))
                .map(|e| self.edition = e)
                .is_some();
        }
        let Some(shortcut) = Shortcut::from_id(id) else {
            return false;
        };
        if value.eq_ignore_ascii_case("none") {
            self.set(shortcut, None);
            return true;
        }
        Keys::parse(value)
            .map(|k| self.set(shortcut, Some(k)))
            .is_some()
    }

    /// `shortcut.<id> = <keys>` lines for every shortcut, after the
    /// edition they were written against.
    pub(crate) fn to_text(self) -> String {
        let lines = Shortcut::ALL.into_iter().map(|s| match self.get(s) {
            Some(keys) => format!("shortcut.{} = {keys}\n", s.id()),
            None => format!("shortcut.{} = none\n", s.id()),
        });
        std::iter::once(format!("shortcut.edition = {EDITION}\n"))
            .chain(lines)
            .collect()
    }
}
