//! The MCP tab: the servers every chat of the project gets, beside the
//! Agent's own tools.

use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use mcsapi_components_gpui::{Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card};

use super::{Agent, nav::Nav};
use crate::{
    mcp::{self},
    store::McpTransport,
    tools,
};

impl Agent {
    /// What a transport is, in a line.
    pub(super) fn transport_label(transport: &McpTransport) -> String {
        match transport {
            McpTransport::Stdio { command, args } => std::iter::once(command.as_str())
                .chain(args.iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join(" "),
            McpTransport::Http { url } => url.clone(),
        }
    }

    pub(super) fn mcp_tab(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(project) = self.project().cloned() else {
            return Nav::note(cx, "Pick a project to manage its MCP servers.").into_any_element();
        };
        let builtin: Vec<AnyElement> = tools::definitions()
            .as_array()
            .into_iter()
            .flatten()
            .map(|tool| {
                Badge::new(tool["name"].as_str().unwrap_or_default().to_owned())
                    .variant(BadgeVariant::Secondary)
                    .into_any_element()
            })
            .collect();
        let servers: Vec<AnyElement> = project
            .mcp_servers
            .iter()
            .enumerate()
            .map(|(index, server)| self.project_server(index, server, cx))
            .collect();
        let from_folders: Vec<AnyElement> = project
            .folders
            .iter()
            .flat_map(|folder| {
                mcp::folder_servers(folder)
                    .into_iter()
                    .map(move |server| (folder.clone(), server))
            })
            .enumerate()
            .map(|(index, (folder, server))| {
                let label = format!(
                    "{} · from {}/.mcp.json",
                    Self::transport_label(&server.transport),
                    folder.display()
                );
                let tools = self.tool_listing(&server, cx);
                Card::new()
                    .title(server.name.clone())
                    .description(label)
                    .child(Self::tools_button(index + 1000, &server, cx))
                    .child(tools)
                    .into_any_element()
            })
            .collect();
        let suggestions: Vec<AnyElement> = mcp::suggested_servers()
            .into_iter()
            .filter(|suggested| {
                !project
                    .mcp_servers
                    .iter()
                    .any(|server| server.name == suggested.name)
            })
            .enumerate()
            .map(|(index, suggested)| {
                let label = format!(
                    "Add {} ({})",
                    suggested.name,
                    Self::transport_label(&suggested.transport)
                );
                Button::new(label)
                    .id(("suggested", index))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let server = suggested.clone();
                        this.update_project(|project| {
                            project
                                .mcp_servers
                                .retain(|existing| existing.name != server.name);
                            project.mcp_servers.push(server);
                        });
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();
        div()
            .id("mcp-scroll")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(Nav::note(
                cx,
                "Every chat in this project gets the Agent's tools plus the servers switched on here.",
            ))
            .child(
                Card::new()
                    .title("desktop")
                    .description("Built in: preview, pm, Nix, derisk, forge, artifacts")
                    .child(div().flex().flex_wrap().gap(px(4.0)).children(builtin)),
            )
            .children(servers)
            .children(from_folders)
            .child(Nav::label(cx, "Add a server"))
            .children(suggestions)
            .child(self.new_server_row(cx))
            .into_any_element()
    }
}
