//! The actions that menus and keys name, and the prompt some of them open.

use crate::{ClosedDrive, FilesApp, Prompt, PromptKind};
use derisk_words::t;

impl FilesApp {
    /// Runs a named action (`folder`, `file`, `rename`, `paste`, `trash`).
    pub fn run_action(&mut self, action: Option<&str>) {
        let Some(browser) = &mut self.browser else {
            return;
        };
        match action {
            Some("folder") => {
                self.prompt = Some(Prompt {
                    kind: PromptKind::NewFolder,
                    text: t!("New folder").into(),
                });
            }
            Some("file") => {
                self.prompt = Some(Prompt {
                    kind: PromptKind::NewFile,
                    text: "New file.txt".into(),
                });
            }
            Some("rename") => {
                if let Some(path) = browser.selection().first().cloned() {
                    let text = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    self.prompt = Some(Prompt {
                        kind: PromptKind::Rename(path),
                        text,
                    });
                }
            }
            Some("paste") => {
                let result = browser.paste().map(|pasted| match pasted.len() {
                    1 => Some(t!("Pasted 1 item").to_owned()),
                    count => Some(t!("Pasted %{count} items", count)),
                });
                self.report(result);
            }
            Some("trash") => {
                let result = browser.trash_selection().map(|trashed| match trashed {
                    1 => Some(t!("Moved 1 item to the trash").to_owned()),
                    count => Some(t!("Moved %{count} items to the trash", count)),
                });
                self.report(result);
            }
            _ => {}
        }
    }

    /// Asks for the password of `drive`.
    pub fn ask_password(&mut self, drive: &ClosedDrive) {
        self.prompt = Some(Prompt {
            kind: PromptKind::Unlock(drive.clone()),
            text: String::new(),
        });
    }

    /// The drive whose password was asked for, and the password that was
    /// typed, once there is one. It closes the prompt.
    pub fn take_password(&mut self) -> Option<(ClosedDrive, String)> {
        let given = self
            .prompt
            .take_if(|prompt| prompt.kind.is_secret() && !prompt.text.is_empty())?;
        match given.kind {
            PromptKind::Unlock(drive) => Some((drive, given.text)),
            _ => None,
        }
    }

    /// Does what the open prompt asks, keeping it open when that fails.
    pub fn submit_prompt(&mut self) {
        let (Some(prompt), Some(browser)) = (self.prompt.take(), &mut self.browser) else {
            return;
        };
        let result = match &prompt.kind {
            PromptKind::NewFolder => browser.create_folder(&prompt.text),
            PromptKind::NewFile => browser.create_file(&prompt.text),
            PromptKind::Rename(path) => browser.rename(path, &prompt.text),
            // The view opens it, as that takes a while.
            PromptKind::Unlock(_) => return,
        };
        if result.is_err() {
            self.prompt = Some(prompt);
        }
        self.report(result.map(|_| None));
    }
}
