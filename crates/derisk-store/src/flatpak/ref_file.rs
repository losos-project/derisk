//! The files that name a Flatpak app or remote.

/// A `.flatpakref` (one app) or `.flatpakrepo` (a remote) file opened in
/// the store.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefFile {
    /// The file's own name, which it is put under where flatpak runs.
    pub name: String,
    /// `true` for a `.flatpakrepo`.
    pub repo: bool,
    /// What it calls itself: the app's ID, or the remote's title.
    pub title: String,
}

impl RefFile {
    /// Reads what `contents` (a file named `name`) is: a flatpakref's
    /// `[Flatpak Ref]` group, or a flatpakrepo's `[Flatpak Repo]`;
    /// `None` for anything else.
    pub fn parse(name: &str, contents: &[u8]) -> Option<Self> {
        let text = std::str::from_utf8(contents).ok()?;
        let mut group = "";
        let (mut repo, mut title, mut app) = (None, None, None);
        for line in text.lines().map(str::trim) {
            if let Some(g) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                group = g;
                if g == "Flatpak Ref" || g == "Flatpak Repo" {
                    repo = Some(g == "Flatpak Repo");
                }
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            if group != "Flatpak Ref" && group != "Flatpak Repo" {
                continue;
            }
            match key.trim() {
                "Name" => app = Some(value.trim().to_owned()),
                "Title" => title = Some(value.trim().to_owned()),
                _ => {}
            }
        }
        let repo = repo?;
        // A file name flatpak and the guest's script both take.
        let safe: String = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || "._-".contains(c) {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let safe = safe.trim_start_matches(['.', '-']).to_owned();
        let title = if repo { title.or(app) } else { app.or(title) };
        Some(Self {
            name: if safe.is_empty() {
                "flatpak".into()
            } else {
                safe
            },
            repo,
            title: title.unwrap_or_else(|| name.to_owned()),
        })
    }

    /// The remote a `.flatpakrepo` is added as: its file name without the
    /// extension, as `flatpak remote-add` would be asked by hand.
    pub fn remote(&self) -> &str {
        self.name.strip_suffix(".flatpakrepo").unwrap_or(&self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ref_files_say_what_they_hold() {
        let app = b"[Flatpak Ref]\nTitle=GNU Image Manipulation Program\nName=org.gimp.GIMP\nBranch=stable\nUrl=https://dl.flathub.org/repo/\nIsRuntime=false\n";
        let file = RefFile::parse("org.gimp.GIMP.flatpakref", app).unwrap();
        assert!(!file.repo);
        assert_eq!(file.title, "org.gimp.GIMP");
        assert_eq!(file.name, "org.gimp.GIMP.flatpakref");

        let repo = b"[Flatpak Repo]\nTitle=Flathub beta\nUrl=https://dl.flathub.org/beta-repo/\n";
        let file = RefFile::parse("flathub beta.flatpakrepo", repo).unwrap();
        assert!(file.repo);
        assert_eq!(file.title, "Flathub beta");
        // A name the guest's script takes, and the remote it becomes.
        assert_eq!(file.name, "flathub_beta.flatpakrepo");
        assert_eq!(file.remote(), "flathub_beta");

        assert_eq!(
            RefFile::parse("x.flatpakref", b"[Desktop Entry]\nName=x\n"),
            None
        );
        assert_eq!(RefFile::parse("x", &[0xff, 0xfe]), None);
        assert_eq!(
            RefFile::parse("../.x", b"[Flatpak Ref]\nName=a.b\n")
                .unwrap()
                .name,
            "_.x"
        );
    }
}
