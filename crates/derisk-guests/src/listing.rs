//! The model's views of its apps: the person's own, a search, and words.

use crate::{GuestApp, GuestModel};

impl GuestModel {
    /// The apps the person installed, not the system's own.
    pub fn installed(&self) -> impl Iterator<Item = &GuestApp> {
        self.apps.iter().filter(|app| !app.system)
    }

    /// The apps the search text matches: all of them while it is empty.
    #[must_use]
    pub fn matching(&self) -> Vec<&GuestApp> {
        let query = self.search.trim().to_lowercase();
        self.apps
            .iter()
            .filter(|app| {
                query.is_empty()
                    || app.name.to_lowercase().contains(&query)
                    || app.id.to_lowercase().contains(&query)
            })
            .collect()
    }

    /// How many apps there are, for the action bar.
    #[must_use]
    pub fn count_text(&self) -> String {
        match self.apps.len() {
            0 => "No apps listed yet".to_owned(),
            1 => "1 app".to_owned(),
            n => format!("{n} apps"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Guest;

    #[test]
    fn matches_by_name_or_id() {
        let mut model = GuestModel::new(Guest::Android);
        let app = |name: &str, system| GuestApp {
            id: format!("org.example.{}", name.to_lowercase()),
            name: name.into(),
            system,
            icon: std::path::PathBuf::new(),
        };
        model.apps = vec![app("Notes", false), app("Settings", true)];
        assert_eq!(model.matching().len(), 2);
        "NOTE".clone_into(&mut model.search);
        assert_eq!(model.matching().len(), 1);
        "example.sett".clone_into(&mut model.search);
        assert_eq!(model.matching()[0].name, "Settings");
        assert_eq!(model.installed().count(), 1);
        assert_eq!(model.count_text(), "2 apps");
    }
}
