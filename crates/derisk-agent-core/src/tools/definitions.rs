//! What each tool does and takes, as MCP's `tools/list` tells the agent.

use serde_json::{Value, json};

#[must_use]
pub fn definitions() -> Value {
    let dir = json!({"type": "string", "description": "Absolute path; defaults to the project's first folder"});
    json!([
        {
            "name": "preview_new",
            "description": "Create a new Rust app that draws with GPUI and mcsapi-components-gpui, and opens as a window of its own on the desktop. Edit src/main.rs afterwards, then call preview_build.",
            "inputSchema": {"type": "object", "required": ["dir", "name"], "properties": {
                "dir": {"type": "string", "description": "Absolute path of the new app's folder; must be empty or not exist yet"},
                "name": {"type": "string", "description": "Cargo package name, such as todo-app"}
            }}
        },
        {
            "name": "preview_build",
            "description": "Build an app with cargo and run it: it opens its own window on the desktop, and the preview tab on the right of the user's Agent window shows whether it is running, with Stop and Restart. Returns cargo's errors on failure. The app is saved as an artifact of this project.",
            "inputSchema": {"type": "object", "required": ["dir"], "properties": {
                "dir": dir,
                "package": {"type": "string", "description": "Cargo package to build in a workspace"},
                "title": {"type": "string", "description": "Name for the artifact; defaults to the package"}
            }}
        },
        {
            "name": "preview_status",
            "description": "Whether the app the preview tab started is still running, for how long, and the last lines it wrote to stderr. Use after preview_build to check the app started.",
            "inputSchema": {"type": "object", "properties": {}}
        },
        {
            "name": "artifact_save",
            "description": "List a file you produced (a document, an image, a release build) under this project's artifacts in the Agent's sidebar.",
            "inputSchema": {"type": "object", "required": ["path", "title"], "properties": {
                "path": {"type": "string"}, "title": {"type": "string"}
            }}
        },
        {
            "name": "nix_build",
            "description": "Build a flake output, such as the LosOS image (.#image) or a package (.#derisk), and return its store paths.",
            "inputSchema": {"type": "object", "required": ["installable"], "properties": {"installable": {"type": "string"}, "dir": dir}}
        },
        {
            "name": "nix_eval",
            "description": "Evaluate a flake attribute without building it, for example a NixOS option.",
            "inputSchema": {"type": "object", "required": ["installable"], "properties": {"installable": {"type": "string"}, "dir": dir}}
        },
        {
            "name": "derisk_state",
            "description": "Describe the derisk desktop: workspaces, windows, focus, tray, failed systemd units, battery.",
            "inputSchema": {"type": "object", "properties": {}}
        },
        {
            "name": "derisk_dispatch",
            "description": "Apply derisk desktop actions in order, for example [{\"action\":\"snap\",\"zone\":\"right\"}]. Call derisk_tools for the full action schema.",
            "inputSchema": {"type": "object", "required": ["actions"], "properties": {"actions": {"type": "array", "items": {"type": "object"}}}}
        },
        {
            "name": "derisk_tools",
            "description": "derisk's own tool list, including every action derisk_dispatch accepts.",
            "inputSchema": {"type": "object", "properties": {}}
        },
        {
            "name": "forge_pull_requests",
            "description": "Open pull requests (GitHub, Forgejo) or merge requests (GitLab) of a folder's origin remote.",
            "inputSchema": {"type": "object", "properties": {"dir": dir}}
        }
    ])
}
