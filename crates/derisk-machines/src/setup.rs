//! What the Machines app finds on the system before it can make a machine:
//! the templates the OS ships.

use std::path::PathBuf;

use derisk_sys::{env, fs};

/// Where under a data directory (`/run/current-system/sw/share` on LosOS)
/// templates live. losos-desktop's `nixos/guest/` builds one into the image
/// here, inside the verity `/usr`, so nobody can swap it for another.
pub const TEMPLATE_DIR: &str = "losos/machines";

/// The extensions `losos-machine` reads a template from: qcow2, or a raw disk.
const TEMPLATE_EXTENSIONS: [&str; 3] = ["qcow2", "raw", "img"];

/// A disk image a machine can be made from.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Template {
    /// The name `losos-machine` gives it, from the file's stem.
    pub name: String,
    /// The image.
    pub path: PathBuf,
}

/// Every template in `data_dirs`, by name, the first directory winning a
/// name two of them have, as XDG data directories do.
#[must_use]
pub fn templates(data_dirs: &[PathBuf]) -> Vec<Template> {
    let mut found: Vec<Template> = Vec::new();
    for dir in data_dirs {
        let Ok(entries) = fs::read_dir(dir.join(TEMPLATE_DIR)) else {
            continue;
        };
        let mut here: Vec<Template> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| TEMPLATE_EXTENSIONS.contains(&e))
                    && fs::is_file(path)
            })
            .filter_map(|path| {
                let name = path.file_stem()?.to_str()?.to_owned();
                Some(Template { name, path })
            })
            .filter(|t| found.iter().all(|f| f.name != t.name))
            .collect();
        here.sort_by(|a, b| a.name.cmp(&b.name));
        found.append(&mut here);
    }
    found
}

/// `$XDG_DATA_DIRS`, or its default, as the spec says.
#[must_use]
pub fn data_dirs() -> Vec<PathBuf> {
    let dirs = env::var_os("XDG_DATA_DIRS").filter(|v| !v.is_empty());
    let dirs = dirs.as_deref().map_or_else(
        || {
            vec![
                PathBuf::from("/usr/local/share"),
                PathBuf::from("/usr/share"),
            ]
        },
        |v| std::env::split_paths(v).collect(),
    );
    dirs.into_iter().filter(|d| d.is_absolute()).collect()
}

/// Whether `losos-machine` would accept `name` for a machine: a lowercase letter, then
/// up to 31 lowercase letters, digits and hyphens. The same rule as
/// `losos-machine`'s, so the app can say so before it runs.
#[must_use]
pub fn valid_name(name: &str) -> bool {
    derisk_settings_model::machine_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "derisk-machines-{name}-{}",
            derisk_sys::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn finds_templates_first_dir_first() {
        let root = scratch("templates");
        let (a, b) = (root.join("a"), root.join("b"));
        for dir in [&a, &b] {
            fs::create_dir_all(dir.join(TEMPLATE_DIR)).unwrap();
        }
        fs::write(a.join(TEMPLATE_DIR).join("losos-guest.qcow2"), "a").unwrap();
        fs::write(a.join(TEMPLATE_DIR).join("README"), "not a disk").unwrap();
        fs::write(b.join(TEMPLATE_DIR).join("losos-guest.raw"), "b").unwrap();
        fs::write(b.join(TEMPLATE_DIR).join("debian.img"), "b").unwrap();

        let found = templates(&[a.clone(), b.clone(), root.join("missing")]);
        let names: Vec<_> = found.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["losos-guest", "debian"]);
        assert_eq!(
            found[0].path,
            a.join(TEMPLATE_DIR).join("losos-guest.qcow2")
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn names() {
        for good in ["work", "a", "dev-2", &"a".repeat(32)] {
            assert!(valid_name(good), "{good}");
        }
        for bad in ["", "Work", "2fa", "-x", "a_b", "a.b", &"a".repeat(33)] {
            assert!(!valid_name(bad), "{bad}");
        }
    }
}
