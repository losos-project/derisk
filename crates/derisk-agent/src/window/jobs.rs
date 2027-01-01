//! Work that runs off the window's thread, and the poll that collects it.

use derisk_words::t;
use std::{path::PathBuf, sync::atomic::Ordering, time::Instant};

use gpui::Context;
use mcsapi_components_gpui::toast;

use super::{Agent, FolderPulls};
use derisk_agent_core::{forge, mcp, mcp::ToolInfo, store::McpServer};

/// How often the store is checked for changes made by another process.
const STORE_POLL: std::time::Duration = std::time::Duration::from_secs(1);

/// What a background thread hands back.
pub(super) enum Job {
    Pulls(Vec<FolderPulls>),
    Tools {
        server: String,
        result: Result<Vec<ToolInfo>, String>,
    },
    Routine {
        name: String,
        result: Result<String, String>,
    },
    /// A folder picked in the desktop's file dialog for a project.
    Folder {
        project: String,
        result: Result<Option<PathBuf>, String>,
    },
}

impl Agent {
    pub(super) fn spawn_job(&self, work: impl FnOnce() -> Job + Send + 'static) {
        let sender = self.jobs.0.clone();
        let wake = self.waker();
        std::thread::spawn(move || {
            if sender.send(work()).is_ok() {
                wake();
            }
        });
    }

    /// Everything that happened off the window's thread since the last poll.
    pub(super) fn poll(&mut self, cx: &mut Context<Self>) {
        let mut changed = self.dirty.swap(false, Ordering::AcqRel);
        while let Ok(job) = self.jobs.1.try_recv() {
            self.apply_job(job, cx);
            changed = true;
        }
        changed |= self.collect_turns();
        changed |= self.answer_control(cx);
        if self.last_poll.elapsed() >= STORE_POLL {
            self.last_poll = Instant::now();
            let modified = self.store.modified();
            // A turn's own saves would reload over the transcript being
            // streamed, so wait for the turns to end.
            if modified != self.store_modified && self.turns.is_empty() {
                self.reload();
                changed = true;
            }
        }
        for message in std::mem::take(&mut self.errors) {
            toast(cx, t!("Something went wrong"), Some(message.into()));
            changed = true;
        }
        if changed {
            cx.notify();
        }
    }

    fn apply_job(&mut self, job: Job, cx: &mut Context<Self>) {
        match job {
            Job::Pulls(pulls) => {
                self.pulls = Some(pulls);
                self.pulls_loading = false;
            }
            Job::Tools { server, result } => {
                self.tool_lists.insert(server, result);
            }
            Job::Routine { name, result } => match result {
                Ok(message) => toast(cx, name, Some(message.into())),
                Err(error) => self.fail(&error),
            },
            Job::Folder { project, result } => match result {
                Ok(Some(folder)) => {
                    let result = self.store.update_projects(|projects| {
                        if let Some(project) = projects.iter_mut().find(|p| p.id == project)
                            && !project.folders.contains(&folder)
                        {
                            project.folders.push(folder);
                        }
                    });
                    self.report(result);
                    self.reload();
                }
                Ok(None) => {}
                Err(error) => self.fail(&error),
            },
        }
    }

    pub(super) fn refresh_pulls(&mut self) {
        let Some(project) = self.project() else {
            return;
        };
        let folders = project.folders.clone();
        self.pulls_project = Some(project.id.clone());
        self.pulls_loading = true;
        self.spawn_job(move || {
            Job::Pulls(
                folders
                    .into_iter()
                    .map(|folder| {
                        let result = forge::repo_for_folder(&folder)
                            .and_then(|repo| {
                                let pulls = forge::open_pull_requests(&repo)?;
                                Ok((repo, pulls))
                            })
                            .map_err(|error| derisk_agent_core::describe(&error));
                        FolderPulls { folder, result }
                    })
                    .collect(),
            )
        });
    }

    pub(super) fn list_tools(&mut self, server: &McpServer) {
        let name = server.name.clone();
        let transport = server.transport.clone();
        self.tool_lists.remove(&name);
        self.spawn_job(move || Job::Tools {
            server: name,
            result: mcp::list_tools(&transport)
                .map_err(|error| derisk_agent_core::describe(&error)),
        });
    }
}
