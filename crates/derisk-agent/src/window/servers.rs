//! The MCP tab's servers and the row that adds one.

use derisk_gpui_kit::frame::Frame;
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled as _, div, px};
use mcsapi_components_gpui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Collapsible, Input, Measure, Switch,
    Tokens,
};

use super::{Agent, fields::Field, nav::Nav};
use derisk_agent_core::{
    mcp::ToolInfo,
    store::{McpServer, McpTransport},
};

impl Agent {
    pub(super) fn project_server(
        &self,
        index: usize,
        server: &McpServer,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let listing = self.tool_listing(server, cx);
        let switch = Switch::new(("server-on", index), server.enabled)
            .name(server.name.clone())
            .on_change(cx.listener(move |this, on: &bool, _, cx| {
                let on = *on;
                this.update_project(|project| {
                    if let Some(server) = project.mcp_servers.get_mut(index) {
                        server.enabled = on;
                    }
                });
                cx.notify();
            }));
        let remove = Button::new(t!("Remove"))
            .id(("server-remove", index))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.update_project(|project| {
                    if index < project.mcp_servers.len() {
                        project.mcp_servers.remove(index);
                    }
                });
                cx.notify();
            }));
        let what = Agent::transport_label(&server.transport);
        let buttons = vec![
            Self::tools_button(index, server, cx),
            remove.into_any_element(),
        ];
        let line = Self::server_line(server, what, buttons, cx).child(listing);
        div()
            .flex()
            .items_start()
            .gap(Measure::space(8.0))
            .child(div().flex_none().mt(Measure::space(12.0)).child(switch))
            .child(div().flex_1().min_w_0().child(line))
            .into_any_element()
    }

    /// `server`'s name and `what` it is, which open to its `buttons`.
    pub(super) fn server_line(
        server: &McpServer,
        what: impl Into<SharedString>,
        buttons: Vec<AnyElement>,
        cx: &Context<Self>,
    ) -> Collapsible {
        let head = Nav::entry(cx, server.name.clone(), what)
            .pt(Measure::space(4.0))
            .pb(Measure::space(4.0));
        let id = format!("server-{}", server.name);
        Frame::actions(id, server.name.clone(), buttons).header(head)
    }

    pub(super) fn tools_button(
        key: usize,
        server: &McpServer,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let server = server.clone();
        Button::new(t!("Tools"))
            .id(("server-tools", key))
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.list_tools(&server);
                cx.notify();
            }))
            .into_any_element()
    }

    /// What a server's tools are, once asked for, or why they could not be.
    pub(super) fn tool_listing(&self, server: &McpServer, cx: &Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        match self.tool_lists.get(&server.name) {
            None => div().into_any_element(),
            Some(Err(error)) => div()
                .text_color(t.destructive)
                .child(error.clone())
                .into_any_element(),
            Some(Ok(tools)) => div()
                .flex()
                .flex_wrap()
                .gap(Measure::space(4.0))
                .children(tools.iter().map(|ToolInfo { name, .. }| {
                    Badge::new(name.clone()).variant(BadgeVariant::Secondary)
                }))
                .into_any_element(),
        }
    }

    pub(super) fn new_server_row(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap(Measure::space(8.0))
            .child(
                div()
                    .w(px(110.0))
                    .child(Input::new(&self.forms.server_name)),
            )
            .child(div().flex_1().child(Input::new(&self.forms.server_target)))
            .child(
                Button::new(t!("Connect"))
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, _, cx| this.add_typed_server(cx))),
            )
            .into_any_element()
    }

    pub(super) fn add_typed_server(&mut self, cx: &mut Context<Self>) {
        let target = Field::get(&self.forms.server_target, cx).trim().to_owned();
        let name = Field::get(&self.forms.server_name, cx).trim().to_owned();
        if name.is_empty() || target.is_empty() || name == "desktop" {
            self.fail(t!(
                "A server needs a name other than desktop, and a URL or command."
            ));
            cx.notify();
            return;
        }
        let transport = if target.starts_with("http://") || target.starts_with("https://") {
            McpTransport::Http { url: target }
        } else {
            let mut words = target.split_whitespace().map(str::to_owned);
            McpTransport::Stdio {
                command: words.next().unwrap_or_default(),
                args: words.collect(),
            }
        };
        let server = McpServer {
            name,
            transport,
            enabled: true,
        };
        self.update_project(|project| {
            project
                .mcp_servers
                .retain(|existing| existing.name != server.name);
            project.mcp_servers.push(server);
        });
        Field::put(&self.forms.server_name, "", cx);
        Field::put(&self.forms.server_target, "", cx);
        cx.notify();
    }
}
