//! The MCP tab: the servers every chat of the project gets, beside the
//! Agent's own tools.

use derisk_gpui_kit::frame::Frame;
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div};
use mcsapi_components_gpui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Collapsible, Measure, ScrollArea,
};

use super::{Agent, nav::Nav};
use derisk_agent_core::{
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
            return Nav::note(cx, t!("Pick a project to manage its MCP servers."))
                .into_any_element();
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
                let button = Self::tools_button(index + 1000, &server, cx);
                Self::server_line(&server, label, vec![button], cx)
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
                let label = t!(
                    "Use %{name} (%{transport})",
                    name = suggested.name,
                    transport = Self::transport_label(&suggested.transport)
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
        ScrollArea::down("mcp-scroll")
            .bar_outside(Frame::BESIDE)
            .gap(Measure::space(8.0))
            .child(
                Nav::entry(cx, "desktop", t!("Built in")).child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(Measure::space(4.0))
                        .children(builtin),
                ),
            )
            .children(servers)
            .children(from_folders)
            .child(
                Collapsible::new("add-server", t!("New server"))
                    .child(Frame::side_by_side(suggestions))
                    .child(self.new_server_row(cx)),
            )
            .into_any_element()
    }
}
