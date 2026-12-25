//! The actions that menus and keys name, and the name prompt some of them
//! open.

use crate::{FilesApp, Prompt, PromptKind};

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
                    text: "New folder".into(),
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
                let result = browser
                    .paste()
                    .map(|p| Some(format!("Pasted {} item(s)", p.len())));
                self.report(result);
            }
            Some("trash") => {
                let result = browser
                    .trash_selection()
                    .map(|n| Some(format!("Moved {n} item(s) to the trash")));
                self.report(result);
            }
            _ => {}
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
        };
        if result.is_err() {
            self.prompt = Some(prompt);
        }
        self.report(result.map(|_| None));
    }
}
